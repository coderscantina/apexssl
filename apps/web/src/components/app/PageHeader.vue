<script setup lang="ts">
/** A page's big title, what the page is for, with its one leading action at the right. */
defineProps<{ title: string; lead?: string }>()
</script>

<template>
  <div class="flex flex-wrap items-end justify-between gap-x-8 gap-y-4">
    <div class="min-w-0">
      <h1 class="page-title break-words">{{ title }}</h1>
      <p
        v-if="lead"
        class="mt-4 max-w-prose text-lg text-muted"
      >
        {{ lead }}
      </p>
    </div>
    <div
      v-if="$slots.default"
      class="flex shrink-0 flex-wrap items-center gap-2"
    >
      <slot />
    </div>
  </div>
</template>
