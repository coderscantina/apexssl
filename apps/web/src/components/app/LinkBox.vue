<script setup lang="ts">
import CopyButton from '@/components/app/CopyButton.vue'

/** A secret or a link shown once: the value in mono, what to do with it, and Copy. */
defineProps<{ title: string; value: string; hint?: string }>()
</script>

<template>
  <div class="rounded-panel bg-surface p-5 ring-1 ring-hairline">
    <p class="font-semibold select-none">{{ title }}</p>
    <p
      class="mt-2 font-mono text-base break-all text-primary"
      data-testid="link-value"
    >
      {{ value }}
    </p>
    <div class="mt-4 flex flex-wrap items-center justify-between gap-3">
      <p
        v-if="hint"
        class="text-muted"
      >
        {{ hint }}
      </p>
      <CopyButton
        :value="value"
        class="ml-auto"
      />
    </div>
  </div>
</template>
