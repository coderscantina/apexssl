<script setup lang="ts">
/** Daily hits as a thin accent line over a faint fill. All zeros draw a flat faint baseline. */
const props = withDefaults(defineProps<{ values: number[]; width?: number; height?: number; area?: number }>(), {
  width: 112,
  height: 28,
  /** Opacity of the fill under the line, in percent. */
  area: 12,
})

const path = computed(() => {
  const max = Math.max(...props.values, 1)
  const step = props.width / Math.max(props.values.length - 1, 1)
  const y = (v: number) => props.height - 2 - (v / max) * (props.height - 4)
  const points = props.values.map((v, i) => `${(i * step).toFixed(1)},${y(v).toFixed(1)}`)
  return { line: `M${points.join(' L')}`, area: `M0,${props.height} L${points.join(' L')} L${props.width},${props.height} Z` }
})
const empty = computed(() => props.values.every((v) => v === 0))
</script>

<template>
  <svg
    :width="width"
    :height="height"
    :viewBox="`0 0 ${width} ${height}`"
    class="block shrink-0 overflow-visible"
    aria-hidden="true"
  >
    <line
      v-if="empty"
      x1="0"
      :x2="width"
      :y1="height - 2"
      :y2="height - 2"
      class="stroke-faint"
      stroke-width="1.5"
      stroke-dasharray="2 3"
    />
    <template v-else>
      <path
        :d="path.area"
        :style="{ fill: `color-mix(in oklch, var(--color-series-primary) ${area}%, transparent)` }"
      />
      <path
        :d="path.line"
        fill="none"
        class="stroke-series-primary"
        stroke-width="1.5"
        stroke-linejoin="round"
        stroke-linecap="round"
      />
    </template>
  </svg>
</template>
