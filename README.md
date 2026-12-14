<div align="center">

<img src="icon.svg" alt="JadeX api" width="96" />

# JadeX api

**开源、自托管、OpenAI 兼容的多上游 AI 网关 —— 单个 Rust 二进制。**

[![GitHub](https://img.shields.io/badge/GitHub-Xiao--Yu--2888%2Fjadex--api-181717?style=flat&logo=github&logoColor=white)](https://github.com/Xiao-Yu-2888/jadex-api)
[![Release](https://img.shields.io/github/v/release/Xiao-Yu-2888/jadex-api?style=flat&logo=git&label=release&color=ff5a1f)](https://github.com/Xiao-Yu-2888/jadex-api/releases)
[![License](https://img.shields.io/badge/license-AGPL--3.0--only-1f883d?style=flat&logo=gnu&logoColor=white)](LICENSE)
[![Self-hosted](https://img.shields.io/badge/self--hosted-docker%20compose-2496ed?style=flat&logo=docker&logoColor=white)](docker-compose.yml)

[![Rust](https://img.shields.io/badge/Rust-2024-e43717?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Vue](https://img.shields.io/badge/Vue-3-3178b6?style=flat&logo=vuedotjs&logoColor=white)](https://vuejs.org)
[![TypeScript](https://img.shields.io/badge/TypeScript-5-3178b6?style=flat&logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![Upstream](https://img.shields.io/badge/upstream-Hermes%20Router-8b5cf6?style=flat&logo=git&logoColor=white)](https://github.com/lioisme/hermes-router)
[![DeepSeek](https://img.shields.io/badge/DeepSeek-official-4d6bfe?style=flat&logo=deepseek&logoColor=white)](https://github.com/deepseek-ai)

[![Stars](https://img.shields.io/github/stars/Xiao-Yu-2888/jadex-api?style=flat&logo=github&logoColor=white&label=stars&color=eab308)](https://github.com/Xiao-Yu-2888/jadex-api/stargazers)
[![Issues](https://img.shields.io/github/issues/Xiao-Yu-2888/jadex-api?style=flat&logo=github&logoColor=white&label=issues&color=ff5a1f)](https://github.com/Xiao-Yu-2888/jadex-api/issues)
[![Last commit](https://img.shields.io/github/last-commit/Xiao-Yu-2888/jadex-api?style=flat&label=last%20commit&color=4c6ef5)](https://github.com/Xiao-Yu-2888/jadex-api/commits/main)

</div>

JadeX api 是 [Hermes Router](https://github.com/lioisme/hermes-router) 的**修改版**（fork），
按 **AGPL-3.0-only** 授权发布。它在同一套「钱包计量 + 按用户密钥 + 路由策略 + 内嵌控制台」
骨架上，重做了门户与移动端界面，并补上了中转站运营最常用的两块能力：**高峰时段定价**与**邀请返利**。

> **与上游的关系**：本项目是修改版，与上游作者无隶属关系，亦未获其背书。
> 上游版权归其作者所有；完整许可文本见 [LICENSE](LICENSE)，修改说明见 [NOTICE](NOTICE)。

---

## 界面预览

| 门户首页 | 关于页 |
|---|---|
| ![门户首页](docs/assets/landing.png) | ![关于页](docs/assets/about.png) |

| 平台模型 | 高峰时段定价 |
|---|---|
| ![平台模型](docs/assets/models.png) | ![高峰时段定价](docs/assets/peak-pricing.png) |

| 我的邀请（含已返利） | 移动端首页 |
|---|---|
| ![我的邀请](docs/assets/invite-rebate.png) | ![移动端首页](docs/assets/mobile-landing.png) |

---

## 为什么用 JadeX api

- **一个入口，四套方言** —— OpenAI Chat Completions / OpenAI Responses / Anthropic Messages / Gemini
  共用同一套驱动与计费链，未知参数（推理控制、`top_k`、厂商私有字段）逐字透传。
- **把钱算清楚** —— 每次推理都过同一个 invoker：校验余额 → 路由 → 调用 → 计量 → 记账，绕不过去；
  钱包、充值、兑换码、冻结与账单一体，生产与消费两侧可对账。
- **中转站的两件刚需** —— 高峰时段按倍率加价（窗口可跨零点、可按模型覆盖或退出），
  被邀请人充值按比例返给邀请人，邀请页直接看累计已返。
- **单二进制自托管** —— Rust + rustls + 内嵌 SQLite，控制台编译期内嵌；一个进程、一个库、一个数据卷。

---

## 特性

### 网关内核（继承自上游）

- **一个 OpenAI 兼容入口**：Chat Completions / Responses / Anthropic Messages / Gemini 四种方言，
  未知参数（推理控制、`top_k`、厂商私有字段）原样透传
- **强制计费**：每次推理都经过同一个 invoker —— 校验余额 → 路由 → 调用 → 计量 → 记账，无法绕过
- **按用户 API 密钥**：`sk-…` 启停 / 删除 / 自助 reveal / 数量上限
- **用量与账单**：调用日志、汇总、按日与时间序列，按密钥归因，缓存 token 计量
- **钱包经济**：micro-USD 余额、在线充值、兑换码、提现、邀请与奖励活动
- **凭证健康**：凭证与路由健康四态（`active / cooling / open / retired`），跨重启保留
- **单二进制部署**：Rust + rustls + 内置 SQLite，控制台编译期内嵌

### 本次修改新增

| 能力 | 说明 |
|---|---|
| **高峰时段定价** | 电价式两档：高峰窗口内按倍率加价，窗口外原价。全局一套窗口/倍率，**平台模型可单独覆盖或关闭**；窗口支持跨零点（`22:00-06:00`），按配置的 UTC 偏移解释 |
| **邀请返利** | 被邀请人充值入账时，按管理员设定的比例（基点，`10000` = 100%）**同事务**返给邀请人；钱包流水独立 `rebate` 类目，失败整单回滚 |
| **全新门户首页** | 左右分栏 Hero + 终端面板（逐行浮现）、协议跑马灯、交替式能力块、控制台风格接入面板；全 CSS 动效，`prefers-reduced-motion` 全关停 |
| **移动端适配** | 首页、设置页页签、接入地址等窄屏重排；长路径允许折行而非截断 |
| **关于页** | 富版式项目级关于页：徽标、能力概览、技术栈、AGPL §5 修改清单、开源致谢、共创邀请、源码入口 |

### 本次修改修复

| 问题 | 根因 | 修复 |
|---|---|---|
| 注册后收不到验证邮件 | 出厂 `email_verification_enabled=false`，注册腿根本不签发验证码 | 出厂改为开启，注册即走事务性 outbox 发码 |
| GitHub 登录失败（一） | GitHub OAuth App 不支持 PKCE，却无条件携带 `code_challenge` / 回传 `code_verifier` | 新增平台能力位 `pkce_supported()`，GitHub 声明 `false` |
| GitHub 登录失败（二） | 默认用户名策略 4–7 位纯英数，第三方用户名全候选被拒 → 500 | 新增候选名强制适配（截断/补位），默认区间放宽到 3–32 |
| 日志里全是服务器 IP | `trusted_proxy_cidrs` 出厂为空集 ⇒ 反代场景下转发头一律被丢弃 | 出厂信任环回 + 全部私网段；新增 NAT 场景一次性告警 |
| 充值后没有返利 | `wallet_transactions.kind` 的 CHECK 约束未包含 `rebate` | 基线约束补齐，返利入账不再回滚 |

---

## 下载

预编译产物在 [Releases](https://github.com/Xiao-Yu-2888/jadex-api/releases) —— 每个 tag 由 CI
在对应平台**原生编译**并附校验和，解压即可运行，无需自备 Rust 与 Node：

| 平台 | 架构 | 文件 |
|---|---|---|
| Linux | x86_64 (amd64) | `jadex-api-<tag>-linux-x86_64.tar.gz` |
| Linux | aarch64 (arm64) | `jadex-api-<tag>-linux-aarch64.tar.gz` |
| Windows | x86_64 | `jadex-api-<tag>-windows-x86_64.zip` |
| 任意平台 | — | `jadex-api-<tag>-source.tar.gz` + `SHA256SUMS` |

macOS 与 Windows ARM64 暂不提供预编译包(GitHub 托管的 macOS 运行器对本站账号长期排队)，
请按 [BUILD.zh-CN.md](BUILD.zh-CN.md) 从源码构建。

```bash
tar xzf jadex-api-v0.0.3-linux-aarch64.tar.gz
cd jadex-api-v0.0.3-linux-aarch64
./jadex-api --port 2017 --db ./jadex.db   # 首个注册账号自动成为管理员
```

---

## 快速开始

### Docker（推荐）

```bash
docker run -d --name jadex-api \
  -p 2017:2017 \
  -v jadex-data:/data \
  jadex-api:latest
```

首次启动会自动建库，并在数据卷内生成主密钥与 JWT 密钥。
打开 `http://<host>:2017`，**第一个注册的账号自动成为管理员**。

### 从源码构建

> 前端 `webui/dist` 是**编译期内嵌**的，必须先构建前端再编译 Rust。

本项目依赖同级的 [`hermes-core`](https://github.com/lioisme/hermes-core)（Cargo 相对路径依赖）：

```bash
git clone https://github.com/Xiao-Yu-2888/jadex-api.git jadex-api
git clone https://github.com/lioisme/hermes-core.git hermes-core
git -C hermes-core checkout --detach "$(tr -d '\r\n' < jadex-api/.github/hermes-core-revision)"
cd jadex-api/webui && npm ci && npm run build && cd ..
cargo build --release -p hermes-router-server
./target/release/hermes-router --port 2017
```

镜像构建：

```bash
docker build -t jadex-api:latest -f Dockerfile .
# 或（需要 hermes-core 与 jadex-api 同级）
docker compose build
```

---

## 配置

优先级：命令行参数 > 环境变量 > 配置文件 > 默认值。完整清单见 `.env.example` 与
[docs/CONFIGURATION.md](docs/CONFIGURATION.md)。

| 变量 | 默认 | 说明 |
|---|---|---|
| `PORT` | `2017` | 监听端口 |
| `BIND_ADDR` | `0.0.0.0` | 绑定地址 |
| `DATABASE_URL` | `jadex-api.db` | SQLite 路径 |
| `HERMES_ROUTER_ENV` | — | 生产环境设为 `production`（Cookie Secure / 日志收紧） |
| `HERMES_ROUTER_PUBLIC_BASE_URL` | — | 第三方登录回调基址，公网 OAuth 必填 |
| `HERMES_ROUTER_TRUSTED_PROXIES` | 环回 + 私网段 | 受信代理 CIDR（反向代理/容器网关） |

**反向代理与真实 IP**：出厂已信任环回与全部私网段，同机 nginx/Caddy 开箱即得客户端 IP；
CDN 回源（公网出口）或跨机反代需在设置页追加网段。`docker run -p` 的端口映射下容器看不到
真实客户端 IP（对端是网桥且无转发头）—— 用 `--network host` 或前置反代。

---

## 管理端要点

- **高峰时段定价**：系统设置 →「账号与登录」；平台模型编辑页可对本模型覆盖或关闭
- **邀请返利**：系统设置 →「账号与登录」→「邀请返利比例」（基点）；用户侧在「我的邀请」看到已返利金额
- **邮件**：系统设置 →「邮件」，配置发件池后验证码邮件才可投递；投递失败可在邮件中心看死信

---

## 数据与备份

| 文件 | 作用 |
|---|---|
| `jadex-api.db` | 主库（SQLite WAL，**一个容器一个库**） |
| `hermes-router.secret` | 主密钥（凭据/邮件/令牌加密；丢失 = 已加密数据无法解密） |
| `hermes-router.jwt-secret` | JWT 签名密钥（丢失 = 全部登录态失效） |
| `hermes-router.installed` | 安装标记（防库分叉） |

数据目录与主密钥**不是缓存**，请纳入备份；不要多实例共享同一个 DB 文件。

---

## 共创邀请

这个项目站在上游与社区的成果之上继续演进，**欢迎一起共创**：

| 伙伴 | 关系 | 入口 |
|---|---|---|
| [Hermes Router](https://github.com/lioisme/hermes-router) | 上游原始作品（AGPL-3.0-only），本项目的授权来源 | [@lioisme](https://github.com/lioisme) |
| [DeepSeek](https://github.com/deepseek-ai) | 模型与协议侧的长期支持方，网关内置其推理接入 | [@deepseek-ai](https://github.com/deepseek-ai) |

参与方式：提 [Issue](https://github.com/Xiao-Yu-2888/jadex-api/issues) 报问题、开 Pull Request 提补丁、
或在 [Discussions](https://github.com/Xiao-Yu-2888/jadex-api/discussions) 里讨论路线。

---

## 文档

| 主题 | 位置 |
|---|---|
| 架构 | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| API | [docs/API.md](docs/API.md) |
| 配置 | [docs/CONFIGURATION.md](docs/CONFIGURATION.md) |
| 路由 | [docs/ROUTING.md](docs/ROUTING.md) |
| 计费（含高峰定价） | [docs/BILLING.md](docs/BILLING.md) |
| 奖励与邀请 | [docs/REWARDS.md](docs/REWARDS.md) |
| 部署与运维（含真实 IP） | [docs/OPERATIONS.md](docs/OPERATIONS.md) |
| 构建与测试 | [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) |
| 构建与部署（中文） | [BUILD.zh-CN.md](BUILD.zh-CN.md) |

---

## 许可与合规

本项目按 **[AGPL-3.0-only](LICENSE)** 发布，是 [Hermes Router](https://github.com/lioisme/hermes-router)
的修改版。这意味着：

- 你可以运行、研究、修改、再分发本项目；
- **修改版必须以同一许可公开**，并在通过网络提供服务时，向用户提供对应源码（§13）；
- 必须保留原作者的版权声明与许可声明，并显著标注所做的修改（§5）。

对应源码：**本仓库** <https://github.com/Xiao-Yu-2888/jadex-api>，以及上游仓库
<https://github.com/lioisme/hermes-router>。
页脚与站内「关于」页已按上述条款展示归属与源码入口。

第三方品牌与图标归各自权利人所有，仅作指名称谓使用；本项目与任何第三方商标所有者无隶属或背书关系。

---

## 致谢

- 上游作者 [lioisme](https://github.com/lioisme) 与 [Hermes Router](https://github.com/lioisme/hermes-router) 的所有贡献者 —— 本项目的全部架构与网关内核来自他们
- [DeepSeek](https://github.com/deepseek-ai) 在模型与协议侧的长期公开工作
- 站内「关于」页列出的每一件开源依赖（morphicons / lucide / lobe-icons / reka-ui / shadcn-vue / Unovis / Vue 生态 / Rust 生态）
