<script setup lang="ts">
import { fmt } from '~/data/mock'

/**
 * Daily hits as bars, today's bar (still running) hatched. Axis text is body size.
 * Hovering a bar is left to the real app; the prototype shows the busiest day's value.
 */
const props = withDefaults(defineProps<{ values: number[]; height?: number }>(), { height: 140 })
const max = computed(() => Math.max(...props.values, 1))
const peak = computed(() => props.values.indexOf(max.value))
</script>

<template>
  <div class="select-none">
    <div
      class="relative flex items-end gap-[3px] border-b border-hairline"
      :style="{ height: `${height}px` }"
    >
      <div class="pointer-events-none absolute inset-x-0 top-0 border-t border-dashed border-divider" />
      <div class="pointer-events-none absolute inset-x-0 top-1/2 border-t border-dashed border-divider" />
      <span
        v-for="(v, i) in values"
        :key="i"
        class="relative min-w-0 flex-1 rounded-t-[3px]"
        :class="i === values.length - 1 ? 'bg-[repeating-linear-gradient(135deg,var(--series-primary)_0_2px,transparent_2px_5px)] ring-1 ring-series-primary/60 ring-inset' : 'bg-series-primary'"
        :style="{ height: `${Math.max(2, (v / max) * 100)}%` }"
      />
      <span class="absolute -top-0.5 right-0 -translate-y-full text-xs text-muted tabular-nums">{{ fmt(max) }}</span>
    </div>
    <div class="mt-1.5 flex justify-between text-sm text-muted">
      <span>Oct 31</span>
      <span>Busiest {{ ['Sat', 'Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri'][peak % 7] }}, {{ fmt(max) }}</span>
      <span>Today</span>
    </div>
  </div>
</template>
