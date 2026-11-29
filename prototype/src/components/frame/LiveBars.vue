<script setup lang="ts">
/** Requests per minute as tiny bars, the current minute in full ink. */
const props = withDefaults(defineProps<{ values: number[]; height?: number }>(), { height: 14 })
const max = computed(() => Math.max(...props.values, 1))
</script>

<template>
  <svg
    :width="values.length * 3 - 1"
    :height="height"
    class="block shrink-0"
    aria-hidden="true"
  >
    <rect
      v-for="(v, i) in values"
      :key="i"
      :x="i * 3"
      :y="height - Math.max(2, (v / max) * height)"
      width="2"
      :height="Math.max(2, (v / max) * height)"
      rx="0.5"
      :class="i === values.length - 1 ? 'fill-primary' : 'fill-muted/45'"
    />
  </svg>
</template>
