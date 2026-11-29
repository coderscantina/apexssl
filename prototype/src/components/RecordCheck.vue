<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import type { DnsRecord } from '~/data/mock'

/** One DNS record's live check, in words. Found is a quiet check plus the word. */
const props = defineProps<{ record: DnsRecord; compact?: boolean }>()
</script>

<template>
  <span
    v-if="props.record.state === 'found'"
    class="inline-flex items-center gap-1.5 text-sm text-status-up"
  >
    <Icon
      name="lucide:check"
      size="16"
    />
    <span class="text-foreground">Found</span>
  </span>
  <span
    v-else-if="props.record.state === 'waiting'"
    class="inline-flex items-center gap-2 text-sm text-muted"
  >
    <span class="relative grid size-4 place-items-center">
      <span class="absolute size-2 rounded-full bg-accent-text/40 motion-safe:animate-ping" />
      <span class="size-2 rounded-full bg-accent-text" />
    </span>
    Not found yet
  </span>
  <span
    v-else
    class="inline-flex min-w-0 items-center gap-1.5 text-sm text-destructive"
  >
    <Icon
      name="lucide:circle-alert"
      size="16"
      class="shrink-0"
    />
    <span class="truncate">{{ compact ? 'Wrong value' : 'Points elsewhere' }}</span>
  </span>
</template>
