<script setup lang="ts">
/**
 * 公开门户首页(JadeX api · 第二版全量重写:布局也重排,不只是配色)。
 *
 * 版式(自上而下,与旧版完全不同):
 *   ① **左右分栏 Hero** —— 左:字标 + 一句话 + 双 CTA + 事实条;右:一枚「请求/响应」
 *      终端面板(逐行浮现 + 光标闪烁),把产品价值用一次真实调用的形状讲出来;
 *   ② **协议跑马灯** —— 无限横向滚动的协议/模态带(hover 暂停),代替旧版的静态列表;
 *   ③ **交替式能力块** —— 四枚能力卡左右错位排布,各自从对应侧滑入,带巨大序号水印;
 *   ④ **接入面板** —— 深色控制台面板,两列代码行(CopyableValue 原样保留);
 *   ⑤ **收尾带** —— 大字号行动号召 + 品牌光斑。
 *
 * 硬约束(e2e j31 三态判据,不得破坏):
 *   * `h1` 文本恒等于服务端 `brand_name`(品牌零字面量 V22);
 *   * `landing-features` 内恰 4 枚 `[data-slot="card"]`;
 *   * `landing-ingress` / `landing-ingress-leg` 在场。
 *
 * 动效全为 CSS 关键帧 + 少量 rAF/IO 驱动,**零图片、零动画库**;`prefers-reduced-motion`
 * 下全部关停并直接呈现终态(内容可读性不依赖动画)。
 */
import {
  ArrowRight,
  CreditCard,
  KeyRound,
  LogIn,
  Network,
  PieChart,
  ShieldCheck,
  Sparkles,
  Terminal,
  Waypoints,
} from 'lucide'
import { MorphIcon } from 'morphicons/vue'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import AuthShell from '@/components/layout/AuthShell.vue'
import CopyButton from '@/components/app/CopyButton.vue'
import { CopyableValue } from '@/lib/components'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { useBrandStore } from '@/stores/brand'
import { usePublicConfigStore } from '@/stores/public-config'
import { useSessionStore } from '@/stores/session'
import { t } from '@/locales'
import { protocolLabel } from '@/lib/domain/protocolLabels'
import { APP_LOGO_URL } from '@/lib/brandIcons'

const brand = useBrandStore()
const config = usePublicConfigStore()
const session = useSessionStore()

const authed = computed(() => session.isAuthed)
const ingressLegs = computed(() => config.ingressLegs)
const registrationOpen = computed(() => config.registrationEnabled)
const brandReady = computed(() => (brand.brandName ?? '').length > 0)

/** 四枚能力:交替左/右排布,序号水印 01..04 */
const FEATURES = [
  { icon: Network, titleKey: 'landing.featureGatewayTitle', bodyKey: 'landing.featureGatewayBody' },
  { icon: PieChart, titleKey: 'landing.featureAnalyticsTitle', bodyKey: 'landing.featureAnalyticsBody' },
  { icon: KeyRound, titleKey: 'landing.featureKeysTitle', bodyKey: 'landing.featureKeysBody' },
  { icon: CreditCard, titleKey: 'landing.featureBillingTitle', bodyKey: 'landing.featureBillingBody' },
] as const

const FACTS = [
  { icon: Sparkles, key: 'landing.factOpenai' },
  { icon: Waypoints, key: 'landing.factRouting' },
  { icon: ShieldCheck, key: 'landing.factSelfHost' },
] as const

/** 终端面板四行(技术串,不译文;路径与产品文档同源) */
const TERM_LINES = [
  { kind: 'cmd', text: 'curl $BASE/v1/chat/completions \\' },
  { kind: 'opt', text: '  -H "Authorization: Bearer sk-…" \\' },
  { kind: 'opt', text: '  -d \'{"model":"…","stream":true}\'' },
  { kind: 'ok', text: '{ "choices": [ … ], "usage": { … } }' },
] as const

/** 跑马灯内容:优先用真实 ingress 协议;空则退回四类入口名(非编造数字) */
const MARQUEE = computed(() => {
  const legs = ingressLegs.value
  if (legs.length > 0) {
    const names = legs.map(l => (l.protocol ? protocolLabel(l.protocol) : t('landing.ingressImage')))
    return [...new Set(names)]
  }
  return ['OpenAI', 'Anthropic', 'Gemini', 'Images']
})

// ─── 滚动进度 / 鼠标光晕 / 入场揭示 ──────────────────────────────────────────
const root = ref<HTMLElement | null>(null)
const heroEl = ref<HTMLElement | null>(null)
const progress = ref(0)
let observer: IntersectionObserver | null = null
let fallbackTimer: ReturnType<typeof setTimeout> | null = null
let rafPending = false

const reducedMotion = () =>
  typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches

function revealedAll(): void {
  root.value?.querySelectorAll<HTMLElement>('[data-reveal]')
    .forEach(n => n.classList.add('is-revealed'))
}

function bindReveal(): void {
  const nodes = root.value?.querySelectorAll<HTMLElement>('[data-reveal]:not(.is-revealed)') ?? []
  if (nodes.length === 0) return
  if (reducedMotion() || typeof IntersectionObserver === 'undefined') {
    nodes.forEach(n => n.classList.add('is-revealed'))
    return
  }
  observer ??= new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue
      e.target.classList.add('is-revealed')
      observer?.unobserve(e.target)
    }
  }, { rootMargin: '0px 0px -8% 0px', threshold: 0.06 })
  nodes.forEach(n => observer?.observe(n))
}

/** 顶部阅读进度(细线):只写 CSS 变量 + transform,零布局抖动 */
function onScroll(): void {
  if (rafPending) return
  rafPending = true
  requestAnimationFrame(() => {
    rafPending = false
    const doc = document.documentElement
    const max = doc.scrollHeight - doc.clientHeight
    progress.value = max > 0 ? Math.min(1, Math.max(0, doc.scrollTop / max)) : 0
  })
}

/** 鼠标跟随光晕:指针为精细设备且未要求减少动效时才启用 */
function onHeroMove(ev: PointerEvent): void {
  const el = heroEl.value
  if (!el || reducedMotion()) return
  const rect = el.getBoundingClientRect()
  el.style.setProperty('--mx', `${ev.clientX - rect.left}px`)
  el.style.setProperty('--my', `${ev.clientY - rect.top}px`)
}

watch(brandReady, async (ok) => {
  if (!ok) return
  await nextTick()
  bindReveal()
}, { immediate: true })

onMounted(() => {
  bindReveal()
  window.addEventListener('scroll', onScroll, { passive: true })
  onScroll()
  fallbackTimer = setTimeout(revealedAll, 1800)
})

onBeforeUnmount(() => {
  observer?.disconnect()
  observer = null
  window.removeEventListener('scroll', onScroll)
  if (fallbackTimer) clearTimeout(fallbackTimer)
})
</script>

<template>
  <AuthShell
    wide
    brand-to="/"
  >
    <!-- 顶部阅读进度(纯装饰,aria-hidden) -->
    <div
      aria-hidden="true"
      class="scroll-progress"
      :style="{ transform: `scaleX(${progress})` }"
    />

    <div
      ref="root"
      class="landing flex flex-col gap-10 py-2 sm:gap-20 sm:py-4"
    >
      <!-- ════════ ① 左右分栏 HERO ════════ -->
      <section
        v-if="brandReady"
        ref="heroEl"
        class="hero relative isolate overflow-hidden rounded-[1.75rem] border border-border/60 bg-card"
        @pointermove="onHeroMove"
      >
        <div
          aria-hidden="true"
          class="hero-bg absolute inset-0 -z-10"
        >
          <div class="hero-mesh absolute inset-0" />
          <div class="hero-beam hero-beam-a" />
          <div class="hero-beam hero-beam-b" />
          <div class="hero-spot absolute inset-0" />
        </div>

        <div class="grid items-center gap-6 px-5 py-8 sm:gap-8 sm:px-10 sm:py-14 lg:min-h-[470px] lg:grid-cols-[minmax(0,1.08fr)_minmax(0,0.92fr)] lg:gap-10 lg:py-16">
          <!-- 左:文案 -->
          <div class="flex flex-col items-start gap-4 sm:gap-6">
            <span
              class="hero-in flex items-center gap-1.5 rounded-full border border-border/70 bg-background/60 px-2.5 py-1 text-[11px] font-medium text-muted-foreground backdrop-blur sm:gap-2 sm:px-3 sm:py-1.5 sm:text-xs"
              style="--in-delay: 0ms"
              data-reveal
            >
              <Sparkles class="size-3.5 text-[var(--brand,theme(colors.primary))]" />
              {{ t('landing.heroBadge') }}
            </span>

            <div class="flex flex-col items-start gap-2 sm:flex-row sm:items-center sm:gap-4">
              <img
                :src="APP_LOGO_URL"
                alt=""
                data-app-logo
                class="hero-logo size-10 shrink-0 rounded-xl sm:size-12"
                style="--in-delay: 60ms"
              >
              <!-- h1 文本恒等于品牌名(判据);渐变只作用于绘制 -->
              <h1
                class="hero-in hero-title text-3xl font-bold tracking-tight sm:text-4xl lg:text-[3.4rem] lg:leading-[1.05]"
                style="--in-delay: 90ms"
                data-reveal
              >
                {{ brand.brandName }}
              </h1>
            </div>

            <p
              class="hero-in max-w-xl text-pretty text-sm leading-relaxed text-muted-foreground sm:text-base lg:text-lg"
              style="--in-delay: 150ms"
              data-reveal
            >
              {{ t('landing.heroTagline') }}
            </p>

            <div
              class="hero-in flex flex-wrap items-center gap-3"
              style="--in-delay: 210ms"
              data-reveal
            >
              <template v-if="!authed">
                <RouterLink :to="{ path: '/login', query: { next: '/usage' } }">
                  <Button class="cta-shine h-10 px-5 text-sm sm:h-11 sm:px-7 sm:text-[0.95rem]">
                    <MorphIcon
                      :icon="LogIn"
                      reducedMotion="user"
                      class="size-4"
                    />
                    {{ t('landing.ctaLogin') }}
                  </Button>
                </RouterLink>
                <RouterLink
                  v-if="registrationOpen"
                  :to="{ path: '/register' }"
                >
                  <Button
                    variant="outline"
                    class="h-10 px-5 text-sm sm:h-11 sm:px-7 sm:text-[0.95rem]"
                  >
                    {{ t('landing.ctaRegister') }}
                  </Button>
                </RouterLink>
              </template>
              <template v-else>
                <RouterLink :to="{ path: '/usage' }">
                  <Button class="cta-shine h-10 px-5 text-sm sm:h-11 sm:px-7 sm:text-[0.95rem]">
                    {{ t('landing.ctaConsole') }}
                    <MorphIcon
                      :icon="ArrowRight"
                      reducedMotion="user"
                      class="size-4"
                    />
                  </Button>
                </RouterLink>
              </template>
            </div>

            <ul
              class="hero-in flex flex-wrap items-center gap-x-4 gap-y-1.5 text-[11px] text-muted-foreground sm:gap-x-6 sm:gap-y-2 sm:text-xs"
              style="--in-delay: 270ms"
              data-reveal
            >
              <li
                v-for="f in FACTS"
                :key="f.key"
                class="flex items-center gap-1.5"
              >
                <MorphIcon
                  :icon="f.icon"
                  reducedMotion="user"
                  class="size-3.5 text-[var(--brand,theme(colors.primary))]"
                />
                <span>{{ t(f.key) }}</span>
              </li>
            </ul>
          </div>

          <!-- 右:终端面板(逐行浮现 + 光标) -->
          <div
            class="hero-in term-panel relative"
            style="--in-delay: 200ms"
            data-reveal
            :aria-label="t('landing.termTitle')"
          >
            <div class="term-head">
              <span class="term-dot bg-red-400/70" />
              <span class="term-dot bg-amber-400/70" />
              <span class="term-dot bg-emerald-400/70" />
              <span class="ml-2 flex items-center gap-1.5 text-[11px] text-muted-foreground">
                <Terminal class="size-3" />
                {{ t('landing.termTitle') }}
              </span>
            </div>
            <pre class="term-body"><code><span
              v-for="(line, i) in TERM_LINES"
              :key="i"
              class="term-line"
              :class="`is-${line.kind}`"
              :style="`--line-delay: ${420 + i * 320}ms`"
            >{{ line.text }}
</span><span class="term-caret" aria-hidden="true" /></code></pre>
            <p class="term-foot">
              {{ t('landing.termHint') }}
            </p>
          </div>
        </div>
      </section>

      <!-- ════════ ② 协议跑马灯 ════════ -->
      <section
        v-if="brandReady"
        :aria-label="t('landing.marqueeLabel')"
        class="marquee relative overflow-hidden rounded-xl border border-border/60 bg-card/60 py-3 sm:rounded-2xl sm:py-4"
      >
        <div class="marquee-track">
          <span
            v-for="(m, i) in [...MARQUEE, ...MARQUEE]"
            :key="`${m}-${i}`"
            class="marquee-item"
          >
            <span class="marquee-dot" />
            {{ m }}
          </span>
        </div>
        <div class="marquee-fade marquee-fade-l" aria-hidden="true" />
        <div class="marquee-fade marquee-fade-r" aria-hidden="true" />
      </section>

      <!-- ════════ ③ 交替式能力块(契约:恰 4 枚 card) ════════ -->
      <section
        v-if="brandReady"
        data-testid="landing-features"
        :aria-label="t('a11y.landingFeatures')"
        class="flex flex-col gap-4"
      >
        <Card
          v-for="(f, i) in FEATURES"
          :key="f.titleKey"
          class="feature-row border-border/60 bg-card"
          :class="[
            i % 2 === 1 ? 'sm:ml-16' : 'sm:mr-16',
            i % 2 === 1 ? 'reveal-from-right' : 'reveal-from-left',
          ]"
          :style="`--in-delay: ${i * 60}ms`"
          data-reveal
        >
          <div class="feature-inner">
            <div class="feature-icon">
              <MorphIcon
                :icon="f.icon"
                reducedMotion="user"
                class="size-5 text-muted-foreground transition-colors duration-300 group-hover:text-[var(--brand,theme(colors.primary))]"
              />
            </div>
            <div class="min-w-0 flex-1">
              <CardHeader class="p-0">
                <CardTitle>{{ t(f.titleKey) }}</CardTitle>
              </CardHeader>
              <CardContent class="p-0 pt-2">
                <p class="text-sm leading-relaxed text-muted-foreground">
                  {{ t(f.bodyKey) }}
                </p>
              </CardContent>
            </div>
            <span
              class="feature-index"
              aria-hidden="true"
            >{{ String(i + 1).padStart(2, '0') }}</span>
          </div>
        </Card>
      </section>

      <!-- ════════ ④ 接入面板 ════════ -->
      <section
        v-if="brandReady && ingressLegs.length > 0"
        data-testid="landing-ingress"
        :aria-label="t('a11y.landingIngress')"
        class="ingress-in reveal-from-left flex flex-col gap-4"
        data-reveal
      >
        <div class="flex items-baseline justify-between gap-3">
          <h2 class="text-lg font-semibold text-foreground">
            {{ t('landing.ingressTitle') }}
          </h2>
          <span class="text-xs text-muted-foreground">{{ t('landing.ingressHint') }}</span>
        </div>
        <div class="ingress-panel">
          <div class="ingress-rail" aria-hidden="true" />
          <!-- 桌面/平板:标准 CopyableValue(键上值下 / 双列) -->
          <div class="hidden gap-2 sm:grid sm:grid-cols-2">
            <CopyableValue
              v-for="leg in ingressLegs"
              :key="leg.path"
              layout="stacked"
              :value="leg.path"
              :label="leg.protocol ? protocolLabel(leg.protocol) : t('landing.ingressImage')"
              :copy-label-key="'landing.ingressCopy'"
              data-testid="landing-ingress-leg"
            />
          </div>
          <!-- 手机:顶部协议名 + 右侧复制,路径独占整行(宽度够,`{model}` 不会被折成两截) -->
          <ul class="flex flex-col divide-y divide-border/60 sm:hidden">
            <li
              v-for="leg in ingressLegs"
              :key="`m-${leg.path}`"
              class="relative flex flex-col gap-0.5 py-1.5 pr-10"
            >
              <span class="truncate text-[0.65rem] leading-3 text-muted-foreground">
                {{ leg.protocol ? protocolLabel(leg.protocol) : t('landing.ingressImage') }}
              </span>
              <span class="min-w-0 break-words font-mono text-[0.72rem] leading-4 text-foreground">
                {{ leg.path }}
              </span>
              <CopyButton
                :text="leg.path"
                :label-key="'landing.ingressCopy'"
                class="absolute right-0 top-1/2 size-8! -translate-y-1/2 pointer-coarse:size-8!"
              />
            </li>
          </ul>
        </div>
      </section>

      <!-- ════════ ⑤ 收尾带 ════════ -->
      <section
        v-if="brandReady"
        class="cta-band relative isolate overflow-hidden rounded-2xl border border-border/60 px-5 py-10 text-center sm:rounded-[1.75rem] sm:px-10 sm:py-14"
        data-reveal
      >
        <div
          aria-hidden="true"
          class="cta-band-glow absolute inset-0 -z-10"
        />
        <h2 class="hero-title text-2xl font-bold tracking-tight sm:text-3xl">
          {{ t('landing.ctaBandTitle') }}
        </h2>
        <p class="mx-auto mt-3 max-w-xl text-sm leading-relaxed text-muted-foreground">
          {{ t('landing.ctaBandBody') }}
        </p>
        <div class="mt-7 flex flex-wrap items-center justify-center gap-3">
          <template v-if="!authed">
            <RouterLink :to="{ path: '/login', query: { next: '/usage' } }">
              <Button class="cta-shine h-11 px-7">
                {{ t('landing.ctaLogin') }}
                <MorphIcon
                  :icon="ArrowRight"
                  reducedMotion="user"
                  class="size-4"
                />
              </Button>
            </RouterLink>
          </template>
          <template v-else>
            <RouterLink :to="{ path: '/usage' }">
              <Button class="cta-shine h-11 px-7">
                {{ t('landing.ctaConsole') }}
                <MorphIcon
                  :icon="ArrowRight"
                  reducedMotion="user"
                  class="size-4"
                />
              </Button>
            </RouterLink>
          </template>
        </div>
      </section>
    </div>
  </AuthShell>
</template>

<style scoped>
/* ── 顶部阅读进度:2px 品牌线,只动 transform ─────────────────────────── */
.scroll-progress {
  position: fixed;
  top: 0;
  left: 0;
  z-index: 40;
  height: 2px;
  width: 100%;
  transform-origin: 0 50%;
  transform: scaleX(0);
  background: linear-gradient(90deg,
    transparent,
    var(--brand, #16a34a) 35%,
    color-mix(in oklab, var(--brand, #16a34a) 60%, #fff) 100%);
  transition: transform 120ms linear;
  pointer-events: none;
}

/* ═══════════════ HERO 背景层 ═══════════════ */
.hero-mesh {
  background-image:
    linear-gradient(to right, color-mix(in oklab, currentColor 14%, transparent) 1px, transparent 1px),
    linear-gradient(to bottom, color-mix(in oklab, currentColor 14%, transparent) 1px, transparent 1px);
  background-size: 38px 38px;
  color: var(--foreground, #000);
  mask-image: radial-gradient(ellipse 85% 75% at 55% 20%, #000 25%, transparent 100%);
  opacity: 0.55;
}

/* 两道光束:斜置长条 + 缓慢位移,营造纵深 */
.hero-beam {
  position: absolute;
  width: 46rem;
  height: 12rem;
  border-radius: 9999px;
  filter: blur(60px);
  opacity: 0.5;
  will-change: transform;
}

.hero-beam-a {
  top: -5rem;
  right: -12rem;
  background: color-mix(in oklab, var(--brand, #16a34a) 62%, transparent);
  transform: rotate(-14deg);
  animation: beam-drift-a 24s ease-in-out infinite alternate;
}

.hero-beam-b {
  bottom: -8rem;
  left: -14rem;
  background: color-mix(in oklab, var(--brand, #16a34a) 40%, #38bdf8 22%);
  transform: rotate(10deg);
  animation: beam-drift-b 30s ease-in-out infinite alternate;
}

@keyframes beam-drift-a {
  from { transform: rotate(-14deg) translate3d(0, 0, 0) scale(1); }
  to   { transform: rotate(-10deg) translate3d(-4rem, 2rem, 0) scale(1.1); }
}

@keyframes beam-drift-b {
  from { transform: rotate(10deg) translate3d(0, 0, 0) scale(1.04); }
  to   { transform: rotate(14deg) translate3d(3.5rem, -2.5rem, 0) scale(0.94); }
}

/* 鼠标跟随光晕(指针精细设备上由 JS 写入 --mx/--my) */
.hero-spot {
  background: radial-gradient(22rem 22rem at var(--mx, 70%) var(--my, 20%),
    color-mix(in oklab, var(--brand, #16a34a) 26%, transparent),
    transparent 70%);
  opacity: 0;
  transition: opacity 400ms ease;
}

.hero:hover .hero-spot {
  opacity: 1;
}

/* ═══════════════ 字标 / 徽标 ═══════════════ */
.hero-title {
  background-image: linear-gradient(115deg,
    var(--brand, #16a34a) 0%,
    color-mix(in oklab, var(--brand, #16a34a) 50%, var(--foreground, #000)) 60%,
    var(--foreground, #000) 100%);
  background-size: 180% 100%;
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
  animation: title-flow 12s ease-in-out infinite alternate;
}

@keyframes title-flow {
  from { background-position: 0% 50%; }
  to   { background-position: 100% 50%; }
}

.hero-logo {
  animation: logo-float 7s ease-in-out infinite;
}

@keyframes logo-float {
  0%, 100% { transform: translateY(0) rotate(0deg); }
  50%      { transform: translateY(-4px) rotate(-1.5deg); }
}

/* ═══════════════ 终端面板 ═══════════════ */
.term-panel {
  border-radius: 1rem;
  border: 1px solid color-mix(in oklab, var(--foreground, #000) 12%, transparent);
  background:
    linear-gradient(180deg,
      color-mix(in oklab, var(--card, #fff) 92%, var(--brand, #16a34a) 8%),
      color-mix(in oklab, var(--card, #fff) 98%, transparent));
  box-shadow:
    0 24px 60px -28px color-mix(in oklab, var(--brand, #16a34a) 55%, transparent),
    0 2px 0 0 color-mix(in oklab, var(--foreground, #000) 6%, transparent) inset;
  overflow: hidden;
  animation: term-hover 9s ease-in-out infinite;
}

@keyframes term-hover {
  0%, 100% { transform: translateY(0); }
  50%      { transform: translateY(-6px); }
}

.term-head {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  padding: 0.6rem 0.9rem;
  border-bottom: 1px solid color-mix(in oklab, var(--foreground, #000) 10%, transparent);
  background: color-mix(in oklab, var(--foreground, #000) 4%, transparent);
}

.term-dot {
  width: 0.55rem;
  height: 0.55rem;
  border-radius: 9999px;
}

.term-body {
  margin: 0;
  padding: 0.85rem 0.9rem 0.6rem;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.66rem;
  line-height: 1.7;
  white-space: pre-wrap;
  word-break: break-all;
  color: color-mix(in oklab, var(--foreground, #000) 82%, transparent);
}

/* 每行按 --line-delay 依次浮现;循环播放(呼吸式重放,不打断阅读) */
.term-line {
  display: block;
  opacity: 0;
  animation: term-line-in 480ms ease-out forwards;
  animation-delay: var(--line-delay, 0ms);
}

.term-line.is-opt { color: color-mix(in oklab, var(--foreground, #000) 58%, transparent); }
.term-line.is-ok  { color: color-mix(in oklab, var(--brand, #16a34a) 80%, var(--foreground, #000)); }

@keyframes term-line-in {
  from { opacity: 0; transform: translateX(-6px); }
  to   { opacity: 1; transform: none; }
}

.term-caret {
  display: inline-block;
  width: 0.5rem;
  height: 0.95rem;
  vertical-align: -0.12rem;
  background: var(--brand, #16a34a);
  animation: caret-blink 1.1s steps(2, start) infinite;
  animation-delay: 1.8s;
  opacity: 0;
  animation-fill-mode: forwards;
}

@keyframes caret-blink {
  0%   { opacity: 1; }
  50%  { opacity: 0; }
  100% { opacity: 1; }
}

.term-foot {
  margin: 0;
  padding: 0 1.1rem 0.9rem;
  font-size: 0.68rem;
  color: color-mix(in oklab, var(--foreground, #000) 45%, transparent);
}

/* ═══════════════ 跑马灯 ═══════════════ */
.marquee-track {
  display: flex;
  align-items: center;
  gap: 2.25rem;
  width: max-content;
  animation: marquee-scroll 22s linear infinite;
}

.marquee:hover .marquee-track {
  animation-play-state: paused;
}

.marquee-item {
  display: inline-flex;
  align-items: center;
  gap: 0.6rem;
  font-size: 0.72rem;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: color-mix(in oklab, var(--foreground, #000) 55%, transparent);
  white-space: nowrap;
}

.marquee-dot {
  width: 0.3rem;
  height: 0.3rem;
  border-radius: 9999px;
  background: var(--brand, #16a34a);
  opacity: 0.6;
}

@keyframes marquee-scroll {
  from { transform: translateX(0); }
  to   { transform: translateX(-50%); }
}

.marquee-fade {
  position: absolute;
  top: 0;
  bottom: 0;
  width: 3rem;
  pointer-events: none;
}

.marquee-fade-l {
  left: 0;
  background: linear-gradient(90deg, var(--card, #fff), transparent);
}

.marquee-fade-r {
  right: 0;
  background: linear-gradient(270deg, var(--card, #fff), transparent);
}

/* ═══════════════ 能力块 ═══════════════ */
.feature-row {
  position: relative;
  overflow: hidden;
  transition:
    transform 300ms cubic-bezier(0.22, 1, 0.36, 1),
    border-color 300ms ease,
    box-shadow 300ms ease;
}

.feature-row:hover {
  transform: translateY(-2px);
  border-color: color-mix(in oklab, var(--brand, #16a34a) 42%, var(--border, #e5e7eb));
  box-shadow: 0 18px 48px -26px color-mix(in oklab, var(--brand, #16a34a) 60%, transparent);
}

.feature-inner {
  display: flex;
  align-items: flex-start;
  gap: 1rem;
  padding: 1rem 1.1rem;
}

.feature-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 2.4rem;
  height: 2.4rem;
  flex-shrink: 0;
  border-radius: 0.75rem;
  background: color-mix(in oklab, var(--brand, #16a34a) 10%, transparent);
  transition: background-color 300ms ease, transform 300ms cubic-bezier(0.22, 1, 0.36, 1);
}

.feature-row:hover .feature-icon {
  background: color-mix(in oklab, var(--brand, #16a34a) 20%, transparent);
  transform: scale(1.08) rotate(-3deg);
}

/* 巨大序号水印:纯装饰,不参与可读内容 */
.feature-index {
  position: absolute;
  right: 0.9rem;
  bottom: -1.4rem;
  font-size: 3.2rem;
  font-weight: 800;
  line-height: 1;
  letter-spacing: -0.04em;
  color: color-mix(in oklab, var(--brand, #16a34a) 14%, transparent);
  pointer-events: none;
  user-select: none;
  transition: color 300ms ease, transform 300ms cubic-bezier(0.22, 1, 0.36, 1);
}

.feature-row:hover .feature-index {
  color: color-mix(in oklab, var(--brand, #16a34a) 24%, transparent);
  transform: translateY(-3px);
}

/* ═══════════════ 接入面板 ═══════════════ */
.ingress-panel {
  position: relative;
  border-radius: 1rem;
  border: 1px solid color-mix(in oklab, var(--foreground, #000) 12%, transparent);
  background:
    linear-gradient(180deg,
      color-mix(in oklab, var(--foreground, #000) 4%, var(--card, #fff)),
      var(--card, #fff));
  padding: 0.5rem 0.75rem 0.5rem 0.9rem;
  overflow: hidden;
}

/* 左侧竖向轨道:像控制台的行号栏 */
.ingress-rail {
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  width: 3px;
  background: linear-gradient(180deg,
    var(--brand, #16a34a),
    color-mix(in oklab, var(--brand, #16a34a) 20%, transparent));
  opacity: 0.7;
}

/* ═══════════════ 收尾带 ═══════════════ */
.cta-band {
  background:
    radial-gradient(70% 120% at 50% 0%,
      color-mix(in oklab, var(--brand, #16a34a) 14%, transparent),
      transparent 70%),
    var(--card, #fff);
}

.cta-band-glow {
  background: radial-gradient(28rem 14rem at 50% 120%,
    color-mix(in oklab, var(--brand, #16a34a) 34%, transparent),
    transparent 72%);
  animation: glow-pulse 8s ease-in-out infinite;
}

@keyframes glow-pulse {
  0%, 100% { opacity: 0.55; transform: translateY(0); }
  50%      { opacity: 0.9; transform: translateY(-8px); }
}

/* ═══════════════ 入场 ═══════════════ */
.hero-in,
.reveal-from-left,
.reveal-from-right {
  opacity: 0;
  transition:
    opacity 640ms cubic-bezier(0.22, 1, 0.36, 1),
    transform 640ms cubic-bezier(0.22, 1, 0.36, 1);
  transition-delay: var(--in-delay, 0ms);
  will-change: opacity, transform;
}

.hero-in { transform: translateY(16px); }
.reveal-from-left { transform: translateX(-22px); }
.reveal-from-right { transform: translateX(22px); }

.hero-in.is-revealed,
.reveal-from-left.is-revealed,
.reveal-from-right.is-revealed {
  opacity: 1;
  transform: none;
}

/* ═══════════════ CTA 光扫 ═══════════════ */
.cta-shine {
  position: relative;
  overflow: hidden;
}

.cta-shine::after {
  content: '';
  position: absolute;
  inset: 0;
  background: linear-gradient(100deg, transparent 30%, rgba(255, 255, 255, 0.5) 50%, transparent 70%);
  transform: translateX(-130%);
  transition: transform 750ms ease;
}

.cta-shine:hover::after {
  transform: translateX(130%);
}

/* ═══════════════ 窄屏 / 触屏收敛(Z 序与性能) ═══════════════ */
@media (max-width: 1023px) {
  /* 手机不给终端加持续浮动:小屏上位移会被读成「页面在抖」 */
  .term-panel { animation: none; }
}

@media (hover: none), (pointer: coarse) {
  /* 触屏没有 hover 语义:光晕与光扫都不成立,直接关掉 */
  .hero-spot { display: none; }
  .cta-shine::after { display: none; }
}

@media (min-width: 640px) {
  .ingress-panel { padding: 1rem 1rem 1rem 1.35rem; }
  .term-body { font-size: 0.74rem; padding: 1rem 1.1rem 0.75rem; }
  .marquee-item { font-size: 0.8rem; }
  .marquee-track { gap: 3.25rem; }
  .feature-index { font-size: 4.6rem; }
}

/* ═══════════════ 动效降级 ═══════════════ */
@media (prefers-reduced-motion: reduce) {
  .scroll-progress { transition: none; }
  .hero-beam,
  .hero-logo,
  .hero-title,
  .term-panel,
  .term-line,
  .term-caret,
  .marquee-track,
  .cta-band-glow {
    animation: none !important;
  }

  .term-line,
  .term-caret {
    opacity: 1;
  }

  .hero-spot {
    display: none;
  }

  .hero-in,
  .reveal-from-left,
  .reveal-from-right {
    opacity: 1;
    transform: none;
    transition: none;
  }

  .cta-shine::after { display: none; }

  .feature-row,
  .feature-icon,
  .feature-index { transition: none; }

  .feature-row:hover { transform: none; }
}
</style>
