<script setup lang="ts">
import type { RuleKind } from '~/data/mock'

/** The rule type as a quiet word on a fill chip. Types are not states, so no tone. */
defineProps<{ kind: RuleKind }>()
const label: Record<RuleKind, string> = { exact: 'Exact', prefix: 'Prefix', regex: 'Regex' }
</script>

<template>
  <span class="inline-flex h-6 items-center rounded-md bg-fill-strong px-2 text-xs font-medium text-foreground select-none">{{ label[kind] }}</span>
</template>
