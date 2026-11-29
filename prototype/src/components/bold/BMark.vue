<script setup lang="ts">
/** The ApexSSL mark on an accent tile, the one place the brand color is decoration. */
withDefaults(defineProps<{ size?: number }>(), { size: 40 })
</script>

<template>
  <span
    class="grid shrink-0 place-items-center rounded-[28%] bg-b-accent text-b-on-accent"
    :style="{ width: `${size}px`, height: `${size}px` }"
    aria-hidden="true"
  >
    <svg
      :style="{ width: `${size * 0.52}px`, height: `${size * 0.52}px` }"
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      stroke-width="2.8"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path d="M3 14.5 10 3.5l7 11" />
      <path d="M2.5 18h15" />
    </svg>
  </span>
</template>
