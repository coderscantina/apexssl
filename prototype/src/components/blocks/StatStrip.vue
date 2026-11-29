<script setup lang="ts">
/** A row of figures in one card: the value leads, semibold and larger, the label muted below it. */
defineProps<{ items: { value: string; label: string; detail?: string; tone?: 'attention' }[] }>()
</script>

<template>
  <div class="grid grid-cols-2 overflow-hidden rounded-panel border border-hairline bg-card sm:grid-cols-4">
    <div
      v-for="item in items"
      :key="item.label"
      class="min-w-0 border-divider px-4.5 py-4 not-first:border-l max-sm:nth-3:border-l-0 max-sm:nth-[n+3]:border-t"
    >
      <p
        class="truncate text-[1.625rem] leading-8 font-semibold tabular-nums"
        :class="item.tone === 'attention' ? 'text-warning dark:text-status-pending' : 'text-primary'"
      >
        {{ item.value }}
      </p>
      <p class="mt-0.5 truncate text-xs text-muted select-none">
        {{ item.label }}<span v-if="item.detail"> · {{ item.detail }}</span>
      </p>
    </div>
  </div>
</template>
