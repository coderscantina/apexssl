<script lang="ts">
import type { MessageKey } from '@/plugins/i18n'

/** One stacked part of every bar, bottom first. `accent` is the measure the page is about. */
export interface ChartSeries {
  label: MessageKey
  tone: 'accent' | 'muted' | 'quiet'
}
</script>

<script setup lang="ts">
import { formatStatsDay, formatStatsWeekday } from '@/lib/time'
import { cn } from '@/lib/utils'
import { useI18n } from '@/plugins/i18n'

/**
 * Visits per day as stacked bars, with a readout that doubles as the legend: the range's totals,
 * or one day's numbers while a bar is hovered or picked with the arrow keys. One tab stop.
 */
const props = defineProps<{
  series: readonly ChartSeries[]
  days: readonly { day: string; values: readonly number[] }[]
  /** What the totals cover, e.g. "Last 30 days". */
  caption: string
  /** Bar area height, as a Tailwind class. */
  heightClass?: string
}>()

const { t } = useI18n()
const tones: Record<ChartSeries['tone'], string> = {
  accent: 'bg-accent',
  muted: 'bg-muted/60',
  quiet: 'bg-muted/25',
}

const totalOf = (values: readonly number[]) => values.reduce((sum, value) => sum + value, 0)
const max = computed(() => Math.max(1, ...props.days.map((day) => totalOf(day.values))))
const active = ref<number | null>(null)
watch(() => props.days.length, () => (active.value = null))

const readout = computed(() => {
  const day = active.value === null ? undefined : props.days[active.value]
  if (day) return { caption: formatStatsWeekday(day.day), values: day.values }
  const values = props.series.map((_, index) => totalOf(props.days.map((item) => item.values[index] ?? 0)))
  return { caption: props.caption, values }
})

const labels = computed(() => {
  const { days } = props
  if (days.length === 0) return []
  const picks = [0, Math.floor((days.length - 1) / 2), days.length - 1]
  return [...new Set(picks)].map((index) => ({ index, text: formatStatsDay(days[index]?.day ?? '') }))
})

function onKey(event: KeyboardEvent) {
  const last = props.days.length - 1
  const at = active.value ?? last + 1
  const next = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: last }[event.key]
  if (next === undefined) return
  event.preventDefault()
  active.value = Math.min(last, Math.max(0, next))
}

const height = (value: number) => `${(value / max.value) * 100}%`
</script>

<template>
  <div class="min-w-0">
    <div
      class="flex flex-wrap items-baseline gap-x-6 gap-y-2"
      aria-live="polite"
    >
      <span class="min-w-28 font-semibold tabular-nums">{{ readout.caption }}</span>
      <span
        v-for="(item, index) in series"
        :key="item.label"
        class="flex items-baseline gap-2"
      >
        <span
          :class="cn('size-2.5 shrink-0 self-center rounded-[3px]', tones[item.tone])"
          aria-hidden="true"
        />
        <span class="text-muted">{{ t(item.label) }}</span>
        <span class="font-bold tabular-nums">{{ (readout.values[index] ?? 0).toLocaleString('en') }}</span>
      </span>
    </div>

    <div
      tabindex="0"
      role="group"
      :aria-label="`${t('stats.chart')}, ${caption}`"
      :class="cn('relative mt-10 flex items-end gap-px border-b border-hairline sm:gap-0.5', heightClass ?? 'h-56 sm:h-64')"
      @keydown="onKey"
      @mouseleave="active = null"
      @blur="active = null"
    >
      <span
        class="pointer-events-none absolute inset-x-0 top-0 border-t border-dashed border-hairline"
        aria-hidden="true"
      />
      <span
        class="pointer-events-none absolute -top-7 right-0 text-muted tabular-nums"
        aria-hidden="true"
      >
        {{ max.toLocaleString('en') }}
      </span>
      <div
        v-for="(day, index) in days"
        :key="day.day"
        class="flex h-full min-w-0 flex-1 flex-col-reverse transition-opacity motion-safe:duration-100"
        :class="active !== null && active !== index && 'opacity-45'"
        @mouseenter="active = index"
      >
        <span
          v-for="(value, part) in day.values"
          :key="part"
          :class="cn('w-full shrink-0 first:rounded-b-none last:rounded-t-[2px]', tones[series[part]?.tone ?? 'quiet'])"
          :style="{ height: height(value) }"
        />
      </div>
    </div>
    <div
      class="relative mt-2 h-6 text-muted tabular-nums"
      aria-hidden="true"
    >
      <span
        v-for="label in labels"
        :key="label.index"
        class="absolute top-0 whitespace-nowrap"
        :class="
          label.index === 0 ? 'left-0' : label.index === days.length - 1 ? 'right-0' : 'left-1/2 -translate-x-1/2'
        "
      >
        {{ label.text }}
      </span>
    </div>
  </div>
</template>
