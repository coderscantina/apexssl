import { keepPreviousData, useQuery } from '@tanstack/vue-query'
import type { MaybeRefOrGetter } from 'vue'

import { domains, rules } from '@/api/redirects'
import type { ChartSeries } from '@/components/stats/StatsChart.vue'
import type { Rule } from '@/generated'
import { lastDays } from '@/lib/time'

export type { UnmatchedPath } from '@/generated'

/** The links that got the default answer in the last 30 days, busiest first (first page). */
export function useDomainStats(domainId: MaybeRefOrGetter<string>) {
  const query = useQuery({
    queryKey: computed(() => ['domains', 'unmatched', toValue(domainId)]),
    queryFn: () => domains.unmatched(toValue(domainId)),
  })
  return { unmatched: computed(() => query.data.value?.items ?? []) }
}

export const ranges = [7, 30, 90] as const
export type RangeDays = (typeof ranges)[number]

const sum = (values: number[]) => values.reduce((total, value) => total + value, 0)

/**
 * Everything the Stats page shows for one domain over the picked range: visits per day split by
 * how they were answered, the busiest rules, the links with no rule, and one rule's days once a
 * rule is picked. A new range keeps the old numbers on screen until the new ones arrive.
 */
export function useStatsView(domainId: MaybeRefOrGetter<string>) {
  const days = ref<RangeDays>(30)
  const range = computed(() => lastDays(days.value))
  const key = (part: string) => computed(() => ['stats', toValue(domainId), part, range.value.from, range.value.to])

  const daily = useQuery({
    queryKey: key('domain'),
    queryFn: () => domains.stats(toValue(domainId), range.value),
    placeholderData: keepPreviousData,
  })
  const busiest = useQuery({
    queryKey: key('rules'),
    queryFn: () => rules.top(toValue(domainId), { ...range.value, sort: 'hits' }, 8),
    select: (page) => page.items.filter((rule) => rule.hits > 0),
    placeholderData: keepPreviousData,
  })
  const unmatched = useQuery({
    queryKey: key('unmatched'),
    queryFn: () => domains.unmatched(toValue(domainId), range.value, 8),
    select: (page) => page.items,
    placeholderData: keepPreviousData,
  })

  const picked = shallowRef<Rule | null>(null)
  watch(() => toValue(domainId), () => (picked.value = null))
  const ruleDaily = useQuery({
    queryKey: computed(() => ['stats', toValue(domainId), 'rule', picked.value?.id, range.value.from, range.value.to]),
    queryFn: () => rules.stats(toValue(domainId), picked.value?.id ?? '', range.value),
    enabled: computed(() => picked.value !== null),
    placeholderData: keepPreviousData,
  })

  const list = computed(() => daily.data.value?.days ?? [])
  const totals = computed(() => {
    const rule = sum(list.value.map((day) => day.rule_hits))
    const fallback = sum(list.value.map((day) => day.default_hits))
    const noRule = sum(list.value.map((day) => day.unmatched_hits))
    return { visits: rule + fallback, rule, noRule, home: fallback - noRule }
  })
  const ruleShare = computed(() =>
    totals.value.visits > 0 ? Math.round((totals.value.rule / totals.value.visits) * 100) : 0
  )

  /** The chart: one rule's visits once picked, otherwise every visit by how it was answered. */
  const chart = computed<{ series: ChartSeries[]; days: { day: string; values: number[] }[] }>(() => {
    if (picked.value) {
      return {
        series: [{ label: 'stats.series.visits', tone: 'accent' }],
        days: (ruleDaily.data.value?.days ?? []).map(({ day, hits }) => ({ day, values: [hits] })),
      }
    }
    return {
      series: [
        { label: 'stats.series.rule', tone: 'accent' },
        { label: 'stats.series.noRule', tone: 'muted' },
        { label: 'stats.series.home', tone: 'quiet' },
      ],
      days: list.value.map((day) => ({
        day: day.day,
        values: [day.rule_hits, day.unmatched_hits, day.default_hits - day.unmatched_hits],
      })),
    }
  })

  return {
    days,
    totals,
    ruleShare,
    chart,
    loaded: computed(() => daily.data.value !== undefined),
    busiest: computed(() => busiest.data.value),
    unmatched: computed(() => unmatched.data.value),
    picked,
    pick(rule: Rule | null) {
      picked.value = picked.value?.id === rule?.id ? null : rule
    },
  }
}

export type StatsView = ReturnType<typeof useStatsView>
