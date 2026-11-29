<script setup lang="ts">
/** The ApexSSL mark (a peak over a base line) in the accent, with the name beside it. */
defineProps<{ compact?: boolean }>()
</script>

<template>
  <RouterLink
    to="/"
    class="flex h-8 min-w-0 items-center gap-2 rounded-md px-2 text-[0.9375rem] font-semibold text-primary transition-colors hover:bg-fill"
  >
    <svg
      class="size-[18px] shrink-0 text-accent-text"
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      stroke-width="2.4"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path d="M3 14.5 10 3.5l7 11" />
      <path d="M2.5 18h15" />
    </svg>
    <span
      class="truncate tracking-tight"
      :class="compact && 'sr-only'"
      >ApexSSL</span
    >
  </RouterLink>
</template>
