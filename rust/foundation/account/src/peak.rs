//! 高峰时段定价(JadeX api):时段倍率的**唯一判定点**。
//!
//! 中转站通行做法 = 高峰/低谷两档电价式定价:同一模型在白天的繁忙时段按更高
//! 倍率计费。本模块只回答一个问题 —— **此刻的出售倍率应再乘多少**;它不持有
//! 价格、不写账、不参与余额闸以外的任何编排:
//!
//! * 事实源 = `system_settings` 三键(`peak_pricing_enabled` / `peak_window` /
//!   `peak_multiplier_permille`)+ 一条 UTC 偏移键(`peak_window_utc_offset_minutes`);
//!   读侧由 [`refresh`] 在启动与管理员写设置后灌入本模块的进程级快照
//!   (热路径零库往返,`price_book()` 是同步函数,不得在此等待 I/O)。
//! * 窗口形态 = `HH:MM-HH:MM`(本机时钟按时段偏移解释);`start > end` 表示
//!   **跨零点窗口**(如 `22:00-06:00`),两侧闭区间按半开处理以避免重叠秒。
//! * 零兜底纪律与全仓一致:窗口解析失败或键缺失 ⇒ 视为**未启用**,
//!   高峰不加价(宁可少收,不可凭空加价 —— 与 `BRAND_NAME_SEED` 同族的
//!   「配置故障不得被硬编码掩盖」纪律)。

use std::sync::OnceLock;
use std::sync::RwLock;

use sqlx::SqlitePool;

use crate::settings;

/// 倍率分母(与计价核 `MULTIPLIER_PPM_ONE` 同值;此处复述以免 api 层反向依赖)。
const PPM_ONE: i64 = 1_000_000;

/// 进程级快照(启动时与设置写入后更新;读侧无锁争用 = 一次短读锁)。
#[derive(Debug, Clone, Copy)]
pub struct PeakPricing {
    pub enabled: bool,
    /// 窗口起点(当日分钟数,0..1440)
    pub start_min: u32,
    /// 窗口终点(当日分钟数,0..1440;小于起点 = 跨零点)
    pub end_min: u32,
    /// 时段解释用的 UTC 偏移(分钟;480 = UTC+8)
    pub offset_min: i32,
    /// 高峰倍率(ppm;1_000_000 = 1.0×;1000‰ 口径由设置面换算)
    pub multiplier_ppm: i64,
}

impl PeakPricing {
    /// 关闭态 = 恒不加价(出厂值;键缺失/非法时的安全侧)。
    pub const OFF: Self = Self {
        enabled: false,
        start_min: 9 * 60,
        end_min: 22 * 60,
        offset_min: 480,
        multiplier_ppm: PPM_ONE,
    };

    /// 时刻是否落在高峰窗内(含起点、不含终点;跨零点窗口自动分段)。
    pub fn in_window(&self, now_epoch: i64) -> bool {
        if !self.enabled || self.multiplier_ppm == PPM_ONE {
            return false;
        }
        let shifted = now_epoch + i64::from(self.offset_min) * 60;
        // epoch 负值(1970 前)防御性归零即可:口径只关心当日分钟
        let minute_of_day = (shifted.rem_euclid(86_400) / 60) as u32;
        if self.start_min <= self.end_min {
            minute_of_day >= self.start_min && minute_of_day < self.end_min
        } else {
            // 跨零点: [start, 1440) ∪ [0, end)
            minute_of_day >= self.start_min || minute_of_day < self.end_min
        }
    }

    /// 此刻应叠加到出售倍率上的系数(未启用/非高峰 = 1.0×)。
    pub fn factor_ppm(&self, now_epoch: i64) -> i64 {
        if self.in_window(now_epoch) {
            self.multiplier_ppm.max(0)
        } else {
            PPM_ONE
        }
    }
}

fn slot() -> &'static RwLock<PeakPricing> {
    static CELL: OnceLock<RwLock<PeakPricing>> = OnceLock::new();
    CELL.get_or_init(|| RwLock::new(PeakPricing::OFF))
}

/// 写入快照(启动灌入 + 管理员保存设置后刷新;读锁中毒按关闭态降级)。
pub fn set(cfg: PeakPricing) {
    if let Ok(mut guard) = slot().write() {
        *guard = cfg;
    } else {
        tracing::error!("peak pricing lock poisoned; falling back to off");
    }
}

/// 当前快照(克隆;`price_book()` 每请求一次,拷贝 40 字节可忽略)。
pub fn current() -> PeakPricing {
    match slot().read() {
        Ok(guard) => *guard,
        Err(_) => PeakPricing::OFF,
    }
}

/// 此刻的叠加系数(热路径唯一入口)。
pub fn sale_factor_ppm(now_epoch: i64) -> i64 {
    current().factor_ppm(now_epoch)
}


/// 单模型覆盖解析(HOT_HOURS_PER_MODEL):平台模型可自持三列
/// (`peak_pricing_enabled` / `peak_window` / `peak_multiplier_permille`),
/// 任一列为 NULL = 该维度**继承全局**设置。
///
/// 语义纪律:
/// * `enabled = Some(0)` 显式关闭 ⇒ 该模型全时段原价(即使全局开着);
/// * `enabled = Some(1)` ⇒ 即使全局关闭也可生效(单模型试点场景);
/// * 窗口文本非法 ⇒ 该维度按继承处理(不静默变成「全天高峰」);
/// * 倍率维度 = permille(1000 = 平价),与设置面口径一致。
///
/// 返回的是**本次调用的叠加系数**(ppm;1_000_000 = 无变化)。
pub fn model_factor_ppm(
    enabled: Option<i64>,
    window: Option<&str>,
    permille: Option<i64>,
    now_epoch: i64,
) -> i64 {
    if enabled.is_none() && window.is_none() && permille.is_none() {
        return sale_factor_ppm(now_epoch);
    }
    let mut cfg = current();
    match enabled {
        Some(0) => return PPM_ONE,
        Some(_) => cfg.enabled = true,
        None => {}
    }
    if let Some(raw) = window.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some((start, end)) = parse_window(raw) {
            cfg.start_min = start;
            cfg.end_min = end;
        }
    }
    if let Some(p) = permille {
        cfg.multiplier_ppm = p.saturating_mul(1_000);
    }
    cfg.factor_ppm(now_epoch)
}

/// 窗口文本 → (start_min, end_min);非法 = None(调用方按关闭态处理)。
///
/// 接受 `HH:MM-HH:MM`(也接受 `H:MM-H:MM`);两端相等 = 空窗(None)。
pub fn parse_window(raw: &str) -> Option<(u32, u32)> {
    let (a, b) = raw.trim().split_once('-')?;
    let start = parse_hhmm(a)?;
    let end = parse_hhmm(b)?;
    if start == end {
        return None;
    }
    Some((start, end))
}

/// `HH:MM` → 当日分钟数(小时 0..=23、分钟 0..=59;越界 = None)。
pub fn parse_hhmm(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let hour: u32 = h.trim().parse().ok()?;
    let minute: u32 = m.trim().parse().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some(hour * 60 + minute)
}

/// 当日分钟数 → `HH:MM`(设置面回显;与 [`parse_hhmm`] 互逆)。
pub fn format_hhmm(minute_of_day: u32) -> String {
    format!("{:02}:{:02}", (minute_of_day / 60) % 24, minute_of_day % 60)
}


/// 从 `system_settings` 读四键并灌入进程级快照(启动装配 + 管理员保存设置后各调一次)。
///
/// 失败策略:任一键缺失/非法 ⇒ 落**关闭态**(不加价)。这条降级是刻意的 ——
/// 配置坏了不能变成「悄悄多收钱」;日志留 error 供运维定位。
pub async fn refresh(pool: &SqlitePool) {
    let cfg = match load(pool).await {
        Ok(cfg) => cfg,
        Err(e) => {
            tracing::error!(error = %e, "peak pricing config unreadable; falling back to off");
            PeakPricing::OFF
        }
    };
    set(cfg);
}

/// 读库装配(纯读;`refresh` 的唯一依赖)。
pub async fn load(pool: &SqlitePool) -> Result<PeakPricing, settings::ConfigError> {
    let enabled = settings::peak_pricing_enabled(pool).await?;
    let window = settings::peak_window(pool).await?;
    let (start_min, end_min) = parse_window(&window).ok_or(settings::ConfigError::Invalid {
        key: settings::KEY_PEAK_WINDOW,
        value: window.clone(),
    })?;
    let offset_min = settings::peak_utc_offset_minutes(pool).await? as i32;
    let permille = settings::peak_multiplier_permille(pool).await?;
    Ok(PeakPricing {
        enabled,
        start_min,
        end_min,
        offset_min,
        multiplier_ppm: permille.saturating_mul(1_000),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(start: u32, end: u32, ppm: i64) -> PeakPricing {
        PeakPricing {
            enabled: true,
            start_min: start,
            end_min: end,
            offset_min: 480,
            multiplier_ppm: ppm,
        }
    }

    /// 2026-01-01T04:00:00Z == UTC+8 12:00(高峰窗内)
    const NOON_CST: i64 = 1_767_240_000;

    #[test]
    fn window_is_half_open_and_offset_aware() {
        let c = cfg(9 * 60, 22 * 60, 1_500_000);
        assert!(c.in_window(NOON_CST));
        // 08:59 CST(00:59Z)= 起点前 → 窗口外
        assert!(!c.in_window(NOON_CST - 3 * 3600 - 60));
        // 09:00 CST 整点 = 起点(含)
        assert!(c.in_window(NOON_CST - 3 * 3600));
        // 22:00 CST 整点 = 终点(不含)
        assert!(!c.in_window(NOON_CST + 10 * 3600));
    }

    #[test]
    fn overnight_window_wraps_midnight() {
        let c = cfg(22 * 60, 6 * 60, 1_500_000);
        // 23:00 CST
        assert!(c.in_window(NOON_CST + 11 * 3600));
        // 03:00 CST(次日)
        assert!(c.in_window(NOON_CST + 15 * 3600));
        // 12:00 CST
        assert!(!c.in_window(NOON_CST));
    }

    #[test]
    fn disabled_or_identity_multiplier_never_scales() {
        let mut off = cfg(0, 23 * 60 + 59, 2_000_000);
        off.enabled = false;
        assert_eq!(off.factor_ppm(NOON_CST), PPM_ONE);
        assert_eq!(cfg(0, 23 * 60 + 59, PPM_ONE).factor_ppm(NOON_CST), PPM_ONE);
    }

    #[test]
    fn model_override_inherits_and_overrides() {
        // 全局关闭 + 模型自开:模型维可独立生效(试点)
        set(PeakPricing { enabled: false, ..PeakPricing::OFF });
        assert_eq!(model_factor_ppm(Some(1), None, None, NOON_CST), PPM_ONE);
        // 上面窗口仍是 OFF 的 09:00-22:00 且倍率 1.0× ⇒ 平价;给倍率后应加价
        assert_eq!(
            model_factor_ppm(Some(1), Some("00:00-23:59"), Some(2_000), NOON_CST),
            2_000_000
        );
        // 全局开着,模型显式关闭 ⇒ 原价
        set(PeakPricing {
            enabled: true,
            start_min: 0,
            end_min: 23 * 60 + 59,
            offset_min: 480,
            multiplier_ppm: 1_500_000,
        });
        assert_eq!(model_factor_ppm(Some(0), None, None, NOON_CST), PPM_ONE);
        // 无任何覆盖列 ⇒ 吃全局
        assert_eq!(model_factor_ppm(None, None, None, NOON_CST), 1_500_000);
        // 窗口非法 ⇒ 该维度继承(不变成全天)
        assert_eq!(
            model_factor_ppm(None, Some("坏窗口"), None, NOON_CST),
            1_500_000
        );
        set(PeakPricing::OFF);
    }

    #[test]
    fn parse_and_format_roundtrip() {
        assert_eq!(parse_window("09:00-22:00"), Some((540, 1320)));
        assert_eq!(parse_window("22:00-06:00"), Some((1320, 360)));
        assert_eq!(parse_window("9:00 - 22:00"), Some((540, 1320)));
        assert_eq!(parse_window("22:00-22:00"), None);
        assert_eq!(parse_window("nope"), None);
        assert_eq!(parse_hhmm("24:00"), None);
        assert_eq!(format_hhmm(540), "09:00");
    }
}
