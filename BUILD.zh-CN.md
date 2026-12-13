# JadeX api — 构建与部署

本目录是 **JadeX api**（原 hermes-router 改造版）的完整源码。镜像用仓库自带的源码 Dockerfile 构建，
不需要额外安装 Rust / Node（构建在镜像内完成）。

## 一、目录准备（关键）

宿主 Cargo 依赖同级 `hermes-core` 目录（`Cargo.toml` 用的是相对路径依赖），
所以**两个仓库必须放在同一父目录**：

```
some-dir/
├── jadex-api/      ← 本目录（原 hermes-router）
└── hermes-core/    ← 同级依赖
```

**源码压缩包里已附带对齐版本的 `hermes-core/`（同级目录），解压即可构建；**
如果你是自己从 Git 仓库取的代码，则需手补同级克隆：

```bash
git clone https://github.com/lioisme/hermes-core.git hermes-core
# 版本对齐见 jadex-api/.github/hermes-core-revision
git -C hermes-core checkout --detach $(tr -d '\r\n' < jadex-api/.github/hermes-core-revision)
```

## 二、构建镜像

```bash
cd some-dir
docker compose -f jadex-api/docker-compose.yml build      # 或：
docker build -t jadex-api:latest -f jadex-api/Dockerfile .
```

`docker-compose.yml` 里已用 `additional_contexts: hermes-core: ../hermes-core`，
所以 compose 构建不需要拷贝源码（Docker Compose v2.20+ 支持 `additional_contexts`）。

## 三、运行

```bash
docker run -d --name jadex-api \
  -p 2017:2017 \
  -v jadex-data:/data \
  jadex-api:latest
```

- 首次启动自动建库、自动生成主密钥与 JWT 密钥（都在数据卷里，**务必备份**）
- 端口 `2017`，健康检查 `GET /ready`
- **第一个注册的账号自动成为管理员**
- 建议生产补齐：`HERMES_ROUTER_ENV=production`、
  `HERMES_ROUTER_PUBLIC_BASE_URL=https://你的域名`（第三方登录回调用）

## 四、本版新增/修复的关键开关（管理员可见）

| 位置 | 键 | 说明 |
|---|---|---|
| 系统设置 → 账号与登录 | `invite_rebate_bps` | 邀请返利比例（基点，10000 = 100%）。被邀请人充值入账后按此比例返到邀请人钱包，0 = 关闭 |
| 系统设置 → 账号与登录 | `peak_pricing_enabled` / `peak_window` / `peak_multiplier_permille` / `peak_window_utc_offset_minutes` | 高峰时段定价：窗口内按倍率加价，窗口外原价；窗口支持跨零点 |
| 注册/登录 | `email_verification_enabled` | 出厂改为**开启**：注册即签发验证码邮件（旧版出厂关闭 ⇒ 注册根本不发信） |

## 五、不使用 Docker 的本地运行

```bash
cd jadex-api/webui && npm ci && npm run build && cd ..
cargo build --release -p hermes-router-server
./target/release/hermes-router --port 2017 --db ./jadex.db
```

注意：前端 `webui/dist` 是**编译期内嵌**的，改前端后必须重新 `npm run build` 再编译 Rust；
临时调试可用 `STATIC_DIR=/绝对路径/webui/dist` 让运行时读取磁盘目录。

## 六、数据卷内容

| 文件 | 作用 |
|---|---|
| `jadex.db` | 主库（SQLite WAL；**一个容器一个库**，勿多实例共享） |
| `hermes-router.secret` | 主密钥（凭据/邮件/令牌加密；丢失 = 已加密数据无法解密） |
| `hermes-router.jwt-secret` | JWT 签名密钥（丢失 = 全部登录态失效） |
| `hermes-router.installed` | 安装标记（防库分叉） |
