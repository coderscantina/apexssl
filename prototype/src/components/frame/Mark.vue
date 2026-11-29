<script setup lang="ts">
/** A project's or person's initials on a small tile. Projects are square, people are round. */
withDefaults(defineProps<{ label: string; round?: boolean; size?: number }>(), { size: 20 })
</script>

<template>
  <span
    class="grid shrink-0 place-items-center bg-fill-strong font-semibold text-primary select-none"
    :class="round ? 'rounded-full' : 'rounded-[6px]'"
    :style="{ width: `${size}px`, height: `${size}px`, fontSize: `${Math.max(10, Math.round(size * 0.42))}px` }"
    aria-hidden="true"
    >{{ label }}</span
  >
</template>
