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

/** Variant A: the chart leads, the busiest rules and the links with no rule sit side by side below. */
const props = defineProps<{ view: StatsView; domain: Domain; canEdit: boolean }>()
const emit = defineEmits<{ rule: [path: string] }>()
const { t, tc } = useI18n()
const { days, totals, ruleShare, chart, busiest, unmatched, picked, pick } = props.view
</script>

<template>
  <div>
    <p class="mt-4 max-w-prose text-lg text-muted">
      {{ tc('stats.lead', totals.visits, { count: totals.visits.toLocaleString('en'), days }) }}
      <template v-if="totals.visits > 0">{{ t('stats.ruleShare', { share: `${ruleShare}%` }) }}</template>
    </p>

    <Panel
      class="mt-8"
      :title="picked ? t('stats.ruleTitle', { source: prefixBase(picked.source) }) : t('stats.chart')"
    >
      <template
        v-if="picked"
        #actions
      >
        <Button
          variant="ghost"
          size="sm"
          @click="pick(null)"
        >
          <Icon name="lucide:x" />
          {{ t('stats.showAll') }}
        </Button>
      </template>
      <StatsChart
        :series="chart.series"
        :days="chart.days"
        :caption="t('stats.inRange', { days })"
      />
    </Panel>

    <div class="mt-6 grid gap-6 lg:grid-cols-2">
      <Panel
        :title="t('stats.busiest')"
        flush
      >
        <template #actions>
          <Button
            as-child
            variant="ghost"
            size="sm"
          >
            <RouterLink :to="{ name: 'rules-domain', params: { domainId: domain.id } }">
              {{ t('stats.allRules', { count: domain.rule_count.toLocaleString('en') }) }}
              <Icon name="lucide:arrow-right" />
            </RouterLink>
          </Button>
        </template>
        <BusiestRules
          :rules="busiest"
          :picked="picked"
          @pick="pick"
        />
      </Panel>

      <Panel
        :title="t('stats.noRuleTitle')"
        flush
      >
        <EmptyState
          v-if="unmatched && unmatched.length === 0"
          class="border-0 py-8"
          icon="lucide:check"
          :title="t('stats.noRuleEmpty')"
        />
        <ul
          v-else
          class="divide-y divide-hairline"
          :aria-label="t('stats.noRuleTitle')"
        >
          <li
            v-for="item in unmatched"
            :key="item.path"
            class="flex items-center gap-4 px-4.5 py-4"
          >
            <span class="min-w-0 flex-1">
              <span class="block truncate font-mono">{{ item.path }}</span>
              <span class="mt-0.5 block text-sm text-muted">{{ t('stats.lastOn', { day: formatStatsDay(item.last_day) }) }}</span>
            </span>
            <span class="font-bold tabular-nums">{{ item.hits.toLocaleString('en') }}</span>
            <Button
              v-if="canEdit"
              size="sm"
              :aria-label="`${t('stats.addRule')}: ${item.path}`"
              @click="emit('rule', item.path)"
            >
              <Icon name="lucide:plus" />
              {{ t('stats.rule') }}
            </Button>
          </li>
        </ul>
      </Panel>
    </div>
  </div>
</template>
