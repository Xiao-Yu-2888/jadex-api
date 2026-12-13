<script setup lang="ts">
/**
 * 关于页(JadeX api)。
 *
 * 定位:**项目级关于页** —— 用户第三轮令⑰「关于那个页面还是不好看,参考平台关于页」:
 * 参照上游发行版的富信息版式(项目段 + 简介 + 能力 + 技术栈 + 致谢 + 许可 + 商标),
 * 但事实一律落**本仓库**(徽标、源码、署名),上游只作被修改作品的溯源。
 *
 * 合规依据(AGPL-3.0-only,上游 `hermes-router` 的授权):
 *  * §5 —— 修改版必须**显著标注被修改**并保留原版权声明 ⇒ 「本次修改」一节逐条列出;
 *  * §13 —— 通过网站提供服务时,用户必须能获取对应源码 ⇒ 徽标与链接直指本仓库;
 *  * §7/商标 —— 不得暗示原作者背书 ⇒ 共创段与页尾均为中立表述。
 *
 * 徽标用 shields 静态 SVG(`img.shields.io/badge/...`,品牌图标 = simple-icons 数据),
 * 与上游关于页同版式;版本号取构建期注入值,仓库/许可链接指向**本仓库**,不指上游。
 *
 * 品牌名仍零字面量(取 `useBrandStore`,异步 computed,禁解包)。
 */
import { ArrowUpRight, Gauge, Heart, Server, Sparkles, Users, Wallet, Zap } from 'lucide'
import { computed } from 'vue'
import AuthShell from '@/components/layout/AuthShell.vue'
import DriverIcon from '@/components/app/DriverIcon.vue'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { MorphIcon } from 'morphicons/vue'
import { t } from '@/locales'
import type { MessageKey } from '@/locales'
import { APP_LOGO_URL } from '@/lib/brandIcons'
import { CREDITS } from '@/lib/domain/credits'
import {
  PARTNER_DEEPSEEK_NAME,
  PARTNER_DEEPSEEK_URL,
  PROJECT_AUTHOR,
  PROJECT_AUTHOR_URL,
  PROJECT_LICENSE,
  PROJECT_REPO_URL,
  PROJECT_VERSION,
  UPSTREAM_NAME,
  UPSTREAM_REPO_URL,
} from '@/lib/project'
import { useBrandStore } from '@/stores/brand'

const brand = useBrandStore()

/** 许可原文入口(由仓库地址派生,不写第二份主机/路径) */
const LICENSE_URL = `${PROJECT_REPO_URL}/blob/main/LICENSE`
const brandName = computed(() => brand.brandName)

/** 本次修改面(AGPL §5 的显著标注;与 README「本次改动」同源叙述) */
const CHANGES = [
  'about.changeBrand',
  'about.changeLanding',
  'about.changePeak',
  'about.changeRebate',
  'about.changeMobile',
] as const satisfies readonly MessageKey[]

/** 能力概览(四条项目事实,键逐字写全:动态拼键会被零孤儿键判据判红) */
const CAPABILITIES = [
  { icon: Zap, titleKey: 'about.cap1Title' as MessageKey, bodyKey: 'about.cap1Body' as MessageKey },
  { icon: Gauge, titleKey: 'about.cap2Title' as MessageKey, bodyKey: 'about.cap2Body' as MessageKey },
  { icon: Wallet, titleKey: 'about.cap3Title' as MessageKey, bodyKey: 'about.cap3Body' as MessageKey },
  { icon: Server, titleKey: 'about.cap4Title' as MessageKey, bodyKey: 'about.cap4Body' as MessageKey },
]

/**
 * shields 静态徽标(用户令:要参考站那种**带品牌图标**的徽标)。
 *
 * 图标来自 simple-icons(CC0 图形数据),由 shields 服务端合成进 SVG ——
 * 不是 GitHub 的 Octicons(GitHub 图标库只服务 GitHub 自己的界面)。
 */
function shield(label: string, message: string, color: string, logo: string, logoColor = 'white'): string {
  const esc = (v: string) => encodeURIComponent(v).replace(/-/g, '--').replace(/_/g, '__')
  return `https://img.shields.io/badge/${esc(label)}-${esc(message)}-${color}?style=flat&logo=${logo}&logoColor=${logoColor}`
}

const REPO_SLUG = PROJECT_REPO_URL.replace(/^https?:\/\/github\.com\//, '')

/** 项目段徽标:版本 / 许可 / 仓库 */
const PROJECT_BADGES = [
  { id: 'version', src: shield('version', PROJECT_VERSION, 'ff5a1f', 'rust'), href: `${PROJECT_REPO_URL}/releases`, testid: 'about-version' },
  { id: 'license', src: shield('license', PROJECT_LICENSE, '1f883d', 'gnu'), href: LICENSE_URL, testid: 'about-license' },
  { id: 'repo', src: shield('GitHub', REPO_SLUG, '181717', 'github'), href: PROJECT_REPO_URL, testid: 'about-repo' },
] as const

/** 技术栈徽标(成对呈现,版式同参考站) */
const TECH = [
  { id: 'vue', src: shield('Vue 3', 'TypeScript', '3178b6', 'vuedotjs'), href: 'https://vuejs.org' },
  { id: 'css', src: shield('Tailwind CSS v4', 'Vite', '06b6d4', 'tailwindcss'), href: 'https://tailwindcss.com' },
  { id: 'rust', src: shield('Rust', 'Axum', 'e43717', 'rust'), href: 'https://github.com/tokio-rs/axum' },
  { id: 'sql', src: shield('SQLx', 'SQLite', '003b57', 'sqlite'), href: 'https://github.com/launchbadge/sqlx' },
] as const

/** 共创伙伴(署名链接:上游作者 + DeepSeek 官方) */
const PARTNERS = [
  {
    id: 'upstream',
    name: UPSTREAM_NAME,
    url: UPSTREAM_REPO_URL,
    roleKey: 'about.partnerUpstream' as MessageKey,
  },
  {
    id: 'deepseek',
    name: PARTNER_DEEPSEEK_NAME,
    url: PARTNER_DEEPSEEK_URL,
    roleKey: 'about.partnerDeepseek' as MessageKey,
  },
] as const
</script>

<template>
  <AuthShell
    wide
    brand-to="/"
  >
    <div class="about-in flex flex-col gap-8 py-4 sm:gap-10">
      <!-- ── 项目段:徽标 + 名 + 一句话定位 + 本地徽标行 ── -->
      <section class="flex flex-col items-center gap-3 text-center">
        <img
          :src="APP_LOGO_URL"
          alt=""
          data-app-logo
          class="about-logo size-14 sm:size-16"
        >
        <h1
          v-if="brandName"
          class="text-3xl font-bold tracking-tight text-foreground sm:text-4xl"
        >
          {{ brandName }}
        </h1>
        <p class="max-w-2xl text-sm leading-relaxed text-muted-foreground sm:text-base">
          {{ t('about.tagline') }}
        </p>

        <!-- 本地徽标:左图标 / 左名 / 右值,底色取品牌色(等价 shields flat,但不发外部请求) -->
        <div class="flex flex-wrap items-center justify-center gap-2">
          <a
            v-for="b in PROJECT_BADGES"
            :key="b.id"
            :href="b.href"
            target="_blank"
            rel="noopener noreferrer"
            :data-testid="b.testid"
            class="transition-opacity hover:opacity-80"
          >
            <img
              :src="b.src"
              :alt="b.id"
              height="20"
              class="h-5 w-auto"
              loading="lazy"
            >
          </a>
        </div>
      </section>

      <!-- ── 项目简介 ── -->
      <Card class="border-border/60 bg-card">
        <CardHeader>
          <CardTitle>{{ t('about.introTitle') }}</CardTitle>
        </CardHeader>
        <CardContent>
          <p class="text-sm leading-relaxed text-muted-foreground">
            {{ t('about.intro', { name: brandName ?? '', upstream: UPSTREAM_NAME }) }}
          </p>
        </CardContent>
      </Card>

      <!-- ── 能力概览 ── -->
      <section class="flex flex-col gap-3">
        <h2 class="text-lg font-semibold text-foreground">
          {{ t('about.capTitle') }}
        </h2>
        <div class="grid gap-3 sm:grid-cols-2">
          <Card
            v-for="(cap, i) in CAPABILITIES"
            :key="cap.titleKey"
            class="about-cap border-border/60 bg-card"
          >
            <CardContent class="flex gap-3 pt-5">
              <span class="about-cap-icon">
                <MorphIcon
                  :icon="cap.icon"
                  reducedMotion="user"
                  class="size-4"
                />
              </span>
              <div class="flex min-w-0 flex-col gap-1">
                <p class="text-sm font-semibold text-foreground">
                  <span class="about-cap-index">{{ String(i + 1).padStart(2, '0') }}</span>
                  {{ t(cap.titleKey) }}
                </p>
                <p class="text-xs leading-relaxed text-muted-foreground sm:text-sm">
                  {{ t(cap.bodyKey) }}
                </p>
              </div>
            </CardContent>
          </Card>
        </div>
      </section>

      <!-- ── 技术栈 ── -->
      <Card class="border-border/60 bg-card">
        <CardHeader>
          <CardTitle>{{ t('about.techTitle') }}</CardTitle>
        </CardHeader>
        <CardContent>
          <ul class="flex flex-wrap items-center gap-2">
            <li
              v-for="tech in TECH"
              :key="tech.id"
            >
              <a
                :href="tech.href"
                target="_blank"
                rel="noopener noreferrer"
                class="inline-block transition-opacity hover:opacity-80"
              >
                <img
                  :src="tech.src"
                  :alt="tech.id"
                  height="20"
                  class="h-5 w-auto"
                  loading="lazy"
                >
              </a>
            </li>
          </ul>
        </CardContent>
      </Card>

      <!-- ── 本次修改(AGPL §5) ── -->
      <Card class="border-border/60 bg-card">
        <CardHeader>
          <CardTitle>{{ t('about.changesTitle') }}</CardTitle>
        </CardHeader>
        <CardContent>
          <ol class="flex flex-col gap-2">
            <li
              v-for="(c, i) in CHANGES"
              :key="c"
              class="flex gap-2.5 text-sm leading-relaxed text-muted-foreground"
            >
              <span class="about-change-index">{{ String(i + 1).padStart(2, '0') }}</span>
              <span class="min-w-0">{{ t(c) }}</span>
            </li>
          </ol>
        </CardContent>
      </Card>

      <!-- ── 开源致谢 ── -->
      <Card class="border-border/60 bg-card">
        <CardHeader>
          <CardTitle>{{ t('about.creditsTitle') }}</CardTitle>
        </CardHeader>
        <CardContent>
          <ul class="grid gap-x-6 gap-y-3 sm:grid-cols-2">
            <li
              v-for="c in CREDITS"
              :key="c.id"
              class="flex flex-col gap-0.5"
            >
              <a
                :href="c.homepage"
                target="_blank"
                rel="noopener noreferrer"
                class="inline-flex items-center gap-1.5 text-sm font-medium text-foreground hover:underline"
              >
                {{ c.name }}
                <span class="rounded border border-border/70 px-1 py-px text-[0.65rem] font-normal text-muted-foreground">{{ c.license }}</span>
                <MorphIcon
                :icon="ArrowUpRight"
                reducedMotion="user"
                class="size-3 text-muted-foreground"
              />
              </a>
              <p class="text-xs leading-relaxed text-muted-foreground">
                {{ t(c.purposeKey) }}
              </p>
            </li>
          </ul>
        </CardContent>
      </Card>

      <!-- ── 共创邀请 ── -->
      <section class="flex flex-col gap-3">
        <h2 class="flex items-center gap-2 text-lg font-semibold text-foreground">
          <MorphIcon
            :icon="Users"
            reducedMotion="user"
            class="size-4 text-[var(--brand,theme(colors.primary))]"
          />
          {{ t('about.inviteTitle') }}
        </h2>
        <p class="text-sm leading-relaxed text-muted-foreground">
          {{ t('about.inviteBody') }}
        </p>
        <div class="grid gap-3 sm:grid-cols-2">
          <a
            v-for="p in PARTNERS"
            :key="p.id"
            :href="p.url"
            target="_blank"
            rel="noopener noreferrer"
            class="about-partner"
          >
            <span class="about-partner-icon">
              <DriverIcon
                :icon-key="p.id === 'deepseek' ? 'deepseek' : 'hermesagent'"
                size="size-5"
              />
            </span>
            <span class="flex min-w-0 flex-col gap-0.5">
              <span class="flex items-center gap-1 text-sm font-medium text-foreground">
                {{ p.name }}
                <MorphIcon
                :icon="ArrowUpRight"
                reducedMotion="user"
                class="size-3 text-muted-foreground"
              />
              </span>
              <span class="text-xs text-muted-foreground">{{ t(p.roleKey) }}</span>
            </span>
          </a>
        </div>
      </section>

      <!-- ── 许可与源码(AGPL §13) ── -->
      <Card class="border-border/60 bg-card">
        <CardHeader>
          <CardTitle>{{ t('about.licenseTitle') }}</CardTitle>
        </CardHeader>
        <CardContent class="flex flex-col gap-3">
          <p class="text-sm leading-relaxed text-muted-foreground">
            {{ t('about.licenseBody', { license: PROJECT_LICENSE }) }}
          </p>
          <p class="text-sm leading-relaxed text-muted-foreground">
            {{ t('about.sourceBody') }}
          </p>
          <div class="flex flex-col gap-2 sm:flex-row sm:flex-wrap sm:items-center">
            <a
              :href="PROJECT_REPO_URL"
              target="_blank"
              rel="noopener noreferrer"
              class="inline-flex items-center gap-1.5 break-all text-sm font-medium text-foreground hover:underline"
            >
              {{ t('about.sourceLink') }}
              <MorphIcon
                :icon="ArrowUpRight"
                reducedMotion="user"
                class="size-3.5 shrink-0"
              />
            </a>
            <span class="hidden text-muted-foreground sm:inline">·</span>
            <a
              :href="UPSTREAM_REPO_URL"
              target="_blank"
              rel="noopener noreferrer"
              class="inline-flex items-center gap-1.5 break-all text-sm text-muted-foreground hover:underline"
            >
              {{ t('about.upstreamLink', { upstream: UPSTREAM_NAME }) }}
              <MorphIcon
                :icon="ArrowUpRight"
                reducedMotion="user"
                class="size-3.5 shrink-0"
              />
            </a>
          </div>
        </CardContent>
      </Card>

      <!-- ── 署名 / 商标 / 版权 ── -->
      <footer class="flex flex-col items-center gap-2 border-t border-border/50 pt-5 text-center">
        <p class="inline-flex flex-wrap items-center justify-center gap-1.5 text-xs text-muted-foreground">
          {{ t('about.madeByPrefix') }}
          <Heart class="size-3 text-[var(--brand,theme(colors.primary))]" />
          <a
            :href="PROJECT_AUTHOR_URL"
            target="_blank"
            rel="noopener noreferrer"
            class="font-medium text-foreground hover:underline"
          >
            {{ PROJECT_AUTHOR }}
          </a>
          <span>·</span>
          <MorphIcon
                :icon="Sparkles"
                reducedMotion="user"
                class="size-3"
              />
          <span>{{ t('about.madeBySuffix', { upstream: UPSTREAM_NAME }) }}</span>
        </p>
        <p class="max-w-3xl text-xs leading-relaxed text-muted-foreground">
          {{ t('about.trademark', { name: brandName ?? '', upstream: UPSTREAM_NAME }) }}
        </p>
      </footer>
    </div>
  </AuthShell>
</template>

<style scoped>
/* 徽标:本地渲染的 shields flat 形态(左灰键 / 右品牌值),不依赖外部 SVG */






.about-logo {
  animation: about-pop 0.5s cubic-bezier(0.22, 1, 0.36, 1) both;
}

.about-cap {
  transition:
    transform 0.22s ease,
    border-color 0.22s ease;
}

.about-cap:hover {
  transform: translateY(-2px);
  border-color: color-mix(in oklab, var(--brand, #ec4899) 35%, transparent);
}

.about-cap-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 2rem;
  height: 2rem;
  border-radius: 0.5rem;
  color: var(--brand, #ec4899);
  background: color-mix(in oklab, var(--brand, #ec4899) 12%, transparent);
}

.about-cap-index,
.about-change-index {
  font-family: var(--font-mono, ui-monospace, monospace);
  color: color-mix(in oklab, var(--brand, #ec4899) 65%, var(--muted-foreground, #6b7280));
}

.about-cap-index {
  margin-right: 0.35rem;
  font-size: 0.7rem;
}

.about-change-index {
  flex-shrink: 0;
  font-size: 0.72rem;
  line-height: 1.5;
}


.about-partner {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.7rem 0.85rem;
  border-radius: 0.75rem;
  border: 1px solid color-mix(in oklab, var(--foreground, #000) 12%, transparent);
  background: var(--card, #fff);
  transition:
    transform 0.2s ease,
    border-color 0.2s ease;
}

.about-partner:hover {
  transform: translateY(-2px);
  border-color: color-mix(in oklab, var(--brand, #ec4899) 40%, transparent);
}

.about-partner-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 2.25rem;
  height: 2.25rem;
  border-radius: 0.6rem;
  border: 1px solid color-mix(in oklab, var(--foreground, #000) 10%, transparent);
}

.about-in > section,
.about-in > div,
.about-in > footer {
  animation: about-rise 0.5s cubic-bezier(0.22, 1, 0.36, 1) both;
}

.about-in > :nth-child(2) { animation-delay: 0.04s; }
.about-in > :nth-child(3) { animation-delay: 0.08s; }
.about-in > :nth-child(4) { animation-delay: 0.12s; }

@keyframes about-pop {
  from { opacity: 0; transform: scale(0.88); }
  to { opacity: 1; transform: scale(1); }
}

@keyframes about-rise {
  from { opacity: 0; transform: translateY(10px); }
  to { opacity: 1; transform: translateY(0); }
}

@media (prefers-reduced-motion: reduce) {
  .about-logo,
  .about-in > section,
  .about-in > div,
  .about-in > footer {
    animation: none;
  }

  .about-cap:hover,
  .about-partner:hover {
    transform: none;
  }
}
</style>
