<script setup lang="ts">
/** The canvas's first row, 64px over a hairline: the page name, a muted context, actions on the right. */
defineProps<{ title: string; context?: string }>()
</script>

<template>
  <div class="flex min-h-16 shrink-0 flex-wrap items-center gap-x-3 gap-y-2 border-b border-hairline px-shell-page-x py-3 select-none">
    <h1 class="min-w-0 truncate text-[1.0625rem] font-semibold text-primary">{{ title }}</h1>
    <span
      v-if="context"
      class="min-w-0 truncate text-sm text-muted tabular-nums"
      >· {{ context }}</span
    >
    <slot name="after-title" />
    <div class="ml-auto flex shrink-0 items-center gap-2">
      <slot />
    </div>
  </div>
</template>
