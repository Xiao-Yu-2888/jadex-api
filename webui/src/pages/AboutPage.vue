<script setup lang="ts">
/**
 * 关于页(JadeX api)。
 *
 * 定位:**开源发行版声明 + 上游归属**。
 *
 * 合规依据(AGPL-3.0-only,上游 `hermes-router` 的授权):
 *  * §5 —— 修改版必须**显著标注被修改**并保留原版权声明 ⇒ 本页明写「修改版」、
 *    列出改动面、并给出上游项目与其权利人;
 *  * §13 —— 通过网络提供服务时,用户必须能**获取对应源码** ⇒ 本页给出源码仓库
 *    入口(链接常量单源 `lib/project.ts`,发布前替换为实际仓库);
 *  * §7/商标 —— 不得暗示原作者背书 ⇒ 页尾中立声明。
 *
 * 品牌名仍零字面量(取 `useBrandStore`,异步 computed,禁解包)。
 */
import { ArrowUpRight, Scale } from 'lucide'
import { computed } from 'vue'
import AuthShell from '@/components/layout/AuthShell.vue'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { t } from '@/locales'
import { APP_LOGO_URL } from '@/lib/brandIcons'
import {
  PROJECT_LICENSE,
  PROJECT_REPO_URL,
  PROJECT_VERSION,
  UPSTREAM_NAME,
  UPSTREAM_REPO_URL,
} from '@/lib/project'
import { useBrandStore } from '@/stores/brand'

const brand = useBrandStore()
const brandName = computed(() => brand.brandName)

/** 修改面清单(与 README「本次改动」一节同源叙述;逐条可核对) */
const CHANGES = [
  'about.changeBrand',
  'about.changeLanding',
  'about.changePeak',
  'about.changeRebate',
  'about.changeMobile',
] as const
</script>

<template>
  <AuthShell
    wide
    brand-to="/"
  >
    <div class="flex flex-col gap-6 py-4 sm:gap-8">
      <!-- 品牌段 -->
      <section class="flex flex-col items-center gap-3 text-center">
        <img
          :src="APP_LOGO_URL"
          alt=""
          data-app-logo
          class="size-12 sm:size-14"
        >
        <h1
          v-if="brandName"
          class="text-2xl font-bold tracking-tight text-foreground sm:text-3xl"
        >
          {{ brandName }}
        </h1>
        <p class="text-sm text-muted-foreground">
          {{ t('about.tagline') }}
        </p>
        <div class="flex flex-wrap items-center justify-center gap-2 text-xs text-muted-foreground">
          <span class="rounded-full border px-2.5 py-0.5">{{ t('about.versionLabel') }} {{ PROJECT_VERSION }}</span>
          <span class="inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5">
            <Scale class="size-3" />
            {{ PROJECT_LICENSE }}
          </span>
        </div>
      </section>

      <!-- 项目与修改说明 -->
      <Card class="border-border/60 bg-card">
        <CardHeader>
          <CardTitle>{{ t('about.introTitle') }}</CardTitle>
        </CardHeader>
        <CardContent class="flex flex-col gap-3">
          <p class="text-sm leading-relaxed text-muted-foreground">
            {{ t('about.intro', { name: brandName ?? '', upstream: UPSTREAM_NAME }) }}
          </p>
          <ul class="flex flex-col gap-1.5 text-sm text-muted-foreground">
            <li
              v-for="c in CHANGES"
              :key="c"
              class="flex gap-2 leading-relaxed"
            >
              <span class="mt-1.5 size-1 shrink-0 rounded-full bg-[var(--brand,theme(colors.primary))]" />
              <span>{{ t(c) }}</span>
            </li>
          </ul>
        </CardContent>
      </Card>

      <!-- 许可与源码 -->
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
          <div class="flex flex-col gap-2 sm:flex-row sm:flex-wrap">
            <a
              :href="PROJECT_REPO_URL"
              target="_blank"
              rel="noopener noreferrer"
              class="inline-flex items-center gap-1.5 break-all text-sm font-medium text-foreground hover:underline"
            >
              {{ t('about.sourceLink') }}
              <ArrowUpRight class="size-3.5 shrink-0" />
            </a>
            <span class="hidden text-muted-foreground sm:inline">·</span>
            <a
              :href="UPSTREAM_REPO_URL"
              target="_blank"
              rel="noopener noreferrer"
              class="inline-flex items-center gap-1.5 break-all text-sm text-muted-foreground hover:underline"
            >
              {{ t('about.upstreamLink', { upstream: UPSTREAM_NAME }) }}
              <ArrowUpRight class="size-3.5 shrink-0" />
            </a>
          </div>
        </CardContent>
      </Card>

      <!-- 商标 / 无隶属声明 -->
      <p class="text-center text-xs leading-relaxed text-muted-foreground">
        {{ t('about.trademark', { name: brandName ?? '', upstream: UPSTREAM_NAME }) }}
      </p>
    </div>
  </AuthShell>
</template>
