/**
 * Project identity constants.
 *
 * 三件事各有**单一来源**,不得互相冒充:
 *  * 本项目名 / 版本 / 许可:本文件(README 与 LICENSE 是同一批事实的散文表述);
 *  * 上游项目(被修改的原始作品)与其许可:AGPL-3.0-only 要求显著标注,
 *    故单列 [`UPSTREAM_*`] 常量,供关于页与页脚引用;
 *  * 站点品牌(`brand_name`,管理员可改)属实例身份,经 `/api/v1/public/config` 下发。
 *
 * ⚠ 发布前把 `PROJECT_REPO_URL` / `PROJECT_HOMEPAGE` 换成你自己的仓库与域名 ——
 * AGPL §13 要求网络用户能获取对应源码,链接指向错误地址即不合规。
 */
export const PROJECT_NAME = 'JadeX api'

/** 本项目仓库(发布时替换为你的 fork 地址;AGPL §13 的源码获取入口)。 */
export const PROJECT_REPO_URL = 'https://github.com/Xiao-Yu-2888/jadex-api'

/** 本项目站点(可选;空串 = 不在关于页展示)。 */
export const PROJECT_HOMEPAGE = ''

/** 上游原始作品(Hermes Router,Copyright (C) 2026 lioisme)。 */
export const UPSTREAM_NAME = 'Hermes Router'
export const UPSTREAM_REPO_URL = 'https://github.com/lioisme/hermes-router'

/** 许可(AGPL-3.0-only;根 `Cargo.toml`、`LICENSE`、`NOTICE` 三处一致)。 */
export const PROJECT_LICENSE = 'AGPL-3.0-only'

/** 本版维护者(署名链接由仓库 URL 派生,不写第二份主机名)。 */
export const PROJECT_AUTHOR = 'Xiao-Yu-2888'
export const PROJECT_AUTHOR_URL = `${new URL(PROJECT_REPO_URL).origin}/${PROJECT_AUTHOR}`

/** 共创伙伴署名(README「共创邀请」与关于页同源引用)。 */
export const PARTNER_DEEPSEEK_NAME = 'DeepSeek'
export const PARTNER_DEEPSEEK_URL = 'https://github.com/deepseek-ai'

/**
 * Version injected at build time. The fallback is explicit: `'dev'` never
 * pretends to be a release version.
 */
export const PROJECT_VERSION: string = typeof __PROJECT_VERSION__ === 'string' && __PROJECT_VERSION__
  ? __PROJECT_VERSION__
  : 'dev'
