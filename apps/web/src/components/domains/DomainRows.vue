<script setup lang="ts">
import HitBars from '@/components/domains/HitBars.vue'
import StatusWord from '@/components/domains/StatusWord.vue'
import { Skeleton } from '@/components/ui/skeleton'
import type { DomainSummary } from '@/generated'
import { domainStatus } from '@/lib/domains'
import { shortUrl } from '@/lib/rules'
import { useI18n } from '@/plugins/i18n'

/**
 * Domains as large rows: name and project, status in words, where visitors go, 30 days of
 * visits and today's. A working domain opens its rules, any other its setup page.
 */
defineProps<{ domains: DomainSummary[] | undefined; showProject: boolean }>()

const { t } = useI18n()
const to = (domain: DomainSummary) =>
  domainStatus(domain).word === 'working'
    ? { name: 'rules-domain', params: { domainId: domain.id } }
    : { name: 'domain', params: { id: domain.id } }

const columns =
  'grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-6 gap-y-1.5 lg:grid-cols-[minmax(0,1.3fr)_minmax(0,1.15fr)_minmax(0,1.2fr)_9.25rem_5.5rem]'
</script>

<template>
  <div class="overflow-hidden rounded-panel border border-hairline bg-card">
    <div
      :class="columns"
      class="h-14 border-b border-hairline px-7 text-sm text-muted select-none max-lg:hidden"
      aria-hidden="true"
    >
      <span>{{ t('domains.columns.domain') }}</span>
      <span>{{ t('domains.columns.status') }}</span>
      <span>{{ t('domains.columns.target') }}</span>
      <span>{{ t('domains.columns.days') }}</span>
      <span class="text-right">{{ t('domains.columns.today') }}</span>
    </div>
    <ul
      v-if="domains"
      class="divide-y divide-hairline"
      :aria-label="t('home.yourDomains')"
    >
      <li
        v-for="domain in domains"
        :key="domain.id"
        data-testid="domain-row"
      >
        <RouterLink
          :to="to(domain)"
          :class="columns"
          class="px-5 py-5 transition-colors hover:bg-fill/50 motion-safe:duration-100 sm:px-7 lg:py-6"
        >
          <span class="min-w-0">
            <span class="block truncate text-xl leading-tight font-semibold">{{ domain.name }}</span>
            <span
              v-if="showProject"
              class="mt-0.5 block truncate text-muted"
            >
              {{ domain.project_name }}
            </span>
          </span>
          <StatusWord
            :domain="domain"
            class="col-start-1 row-start-2 lg:col-start-auto lg:row-start-auto"
          />
          <span class="truncate font-mono text-sm max-lg:hidden">{{ shortUrl(domain.default_target) }}</span>
          <HitBars
            :days="domain.hits_30d"
            class="max-lg:hidden"
          />
          <span
            class="col-start-2 row-span-2 row-start-1 text-right text-title font-bold tabular-nums lg:col-start-auto lg:row-span-1 lg:row-start-auto"
          >
            {{ domain.hits_today.toLocaleString('en') }}
          </span>
        </RouterLink>
      </li>
    </ul>
    <ul
      v-else
      class="divide-y divide-hairline"
      aria-hidden="true"
    >
      <li
        v-for="i in 3"
        :key="i"
        class="flex items-center gap-6 px-5 py-6 sm:px-7"
      >
        <div class="grid flex-1 gap-2">
          <Skeleton class="h-6 w-48" />
          <Skeleton class="h-4 w-32" />
        </div>
        <Skeleton class="h-6 w-14" />
      </li>
    </ul>
    <slot />
  </div>
</template>
