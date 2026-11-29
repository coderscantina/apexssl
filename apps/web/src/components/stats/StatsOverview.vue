<script setup lang="ts">
import Icon from '@/components/Icon.vue'
import BusiestRules from '@/components/stats/BusiestRules.vue'
import StatsChart from '@/components/stats/StatsChart.vue'
import { Button } from '@/components/ui/button'
import { EmptyState } from '@/components/ui/empty-state'
import { Panel } from '@/components/ui/panel'
import type { StatsView } from '@/composables/useDomainStats'
import type { Domain } from '@/generated'
import { prefixBase } from '@/lib/rules'
import { formatStatsDay } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

/**
 * One domain's stats with the work first: three figures, then the links with no rule as large rows
 * with "Add a rule", and the chart and busiest rules beside them.
 */
const props = defineProps<{ view: StatsView; domain: Domain; canEdit: boolean }>()
const emit = defineEmits<{ rule: [path: string] }>()
const { t, tc } = useI18n()
const { days, totals, ruleShare, chart, busiest, unmatched, picked, pick } = props.view

const top = computed(() => Math.max(1, ...(unmatched.value ?? []).map((item) => item.hits)))
const noRuleShare = computed(() =>
  totals.value.visits > 0 ? Math.round((totals.value.noRule / totals.value.visits) * 100) : 0
)
</script>

<template>
  <div>
    <div class="mt-8 grid gap-4 sm:grid-cols-3">
      <div class="rounded-panel border border-hairline bg-card px-6 py-5">
        <p class="font-heading text-[2.75rem] leading-none font-extrabold tabular-nums">
          {{ totals.visits.toLocaleString('en') }}
        </p>
        <p class="mt-2 text-muted">{{ t('stats.inRange', { days }) }}</p>
      </div>
      <div class="rounded-panel border border-hairline bg-card px-6 py-5">
        <p class="font-heading text-[2.75rem] leading-none font-extrabold tabular-nums">{{ ruleShare }}%</p>
        <p class="mt-2 text-muted">{{ t('stats.series.rule') }}</p>
      </div>
      <div class="rounded-panel bg-accent px-6 py-5 text-accent-foreground">
        <p class="font-heading text-[2.75rem] leading-none font-extrabold tabular-nums">{{ noRuleShare }}%</p>
        <p class="mt-2 font-semibold">{{ t('stats.series.noRule') }}</p>
      </div>
    </div>

    <div class="mt-6 grid items-start gap-6 lg:grid-cols-5">
      <section
        class="overflow-hidden rounded-panel border border-hairline bg-card lg:col-span-3"
        aria-labelledby="no-rule-title"
      >
        <div class="px-5 pt-6 pb-4 sm:px-7">
          <h2
            id="no-rule-title"
            class="text-[2rem] leading-tight"
          >
            {{ tc('stats.noRuleHeadline', totals.noRule, { count: totals.noRule.toLocaleString('en') }) }}
          </h2>
          <p class="mt-1 text-muted">{{ t('stats.noRuleLead') }}</p>
        </div>
        <EmptyState
          v-if="unmatched && unmatched.length === 0"
          class="m-5 mt-0"
          icon="lucide:check"
          :title="t('stats.noRuleEmpty')"
        />
        <ul
          v-else
          class="divide-y divide-hairline border-t border-hairline"
          :aria-label="t('stats.noRuleTitle')"
        >
          <li
            v-for="item in unmatched"
            :key="item.path"
            class="flex flex-wrap items-center gap-x-5 gap-y-3 px-5 py-5 sm:px-7"
          >
            <span class="min-w-0 flex-1 basis-56">
              <span class="block truncate font-mono text-lg">{{ item.path }}</span>
              <span class="mt-1 flex items-center gap-3">
                <span class="h-1.5 max-w-40 flex-1 overflow-hidden rounded-full bg-fill">
                  <span
                    class="block h-full rounded-full bg-muted/60"
                    :style="{ width: `${(item.hits / top) * 100}%` }"
                  />
                </span>
                <span class="text-muted">
                  <span class="font-bold text-primary tabular-nums">{{ item.hits.toLocaleString('en') }}</span>
                  · {{ t('stats.lastOn', { day: formatStatsDay(item.last_day) }) }}
                </span>
              </span>
            </span>
            <Button
              v-if="canEdit"
              @click="emit('rule', item.path)"
            >
              <Icon name="lucide:plus" />
              {{ t('stats.addRule') }}
            </Button>
          </li>
        </ul>
      </section>

      <div class="grid gap-6 lg:col-span-2">
        <Panel :title="picked ? t('stats.ruleTitle', { source: prefixBase(picked.source) }) : t('stats.over')">
          <template
            v-if="picked"
            #actions
          >
            <Button
              variant="ghost"
              size="icon-sm"
              :aria-label="t('stats.showAll')"
              @click="pick(null)"
            >
              <Icon name="lucide:x" />
            </Button>
          </template>
          <StatsChart
            :series="chart.series"
            :days="chart.days"
            :caption="t('stats.inRange', { days })"
            height-class="h-36"
          />
        </Panel>
        <Panel
          :title="t('stats.busiest')"
          flush
        >
          <BusiestRules
            :rules="busiest?.slice(0, 5)"
            :picked="picked"
            dense
            @pick="pick"
          />
          <RouterLink
            :to="{ name: 'rules-domain', params: { domainId: domain.id } }"
            class="flex items-center justify-between border-t border-hairline px-4.5 py-3 font-semibold hover:bg-fill/50"
          >
            {{ t('stats.allRules', { count: domain.rule_count.toLocaleString('en') }) }}
            <Icon name="lucide:arrow-right" />
          </RouterLink>
        </Panel>
      </div>
    </div>
  </div>
</template>
