<script setup lang="ts">
import { Panel } from '~/components/ui/panel'
import { audit } from '~/data/mock'

withDefaults(defineProps<{ limit?: number }>(), { limit: 5 })
</script>

<template>
  <Panel
    title="Recent changes"
    meta="Audit log"
    flush
  >
    <template #actions>
      <a
        href="#"
        class="rounded-md px-2 py-1 text-xs font-medium text-muted transition-colors hover:bg-fill hover:text-primary"
        >Open log</a
      >
    </template>
    <ul>
      <li
        v-for="entry in audit.slice(0, limit)"
        :key="entry.when"
        class="flex h-11 items-center gap-3 border-t border-divider px-4.5 text-sm"
      >
        <span class="min-w-0 flex-1 truncate text-foreground">
          <span class="font-medium text-primary">{{ entry.who }}</span>
          {{ entry.what }}
          <span class="text-primary">{{ entry.subject }}</span>
        </span>
        <span class="shrink-0 text-xs text-muted tabular-nums">{{ entry.when }}</span>
      </li>
    </ul>
  </Panel>
</template>
