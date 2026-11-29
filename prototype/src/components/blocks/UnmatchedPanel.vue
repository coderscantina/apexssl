<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import { Panel } from '~/components/ui/panel'
import { fmt, unmatched } from '~/data/mock'

/** Paths that fell through to the default target, busiest first, each one click from a rule. */
withDefaults(defineProps<{ limit?: number; title?: string; meta?: string }>(), {
  limit: 5,
  title: 'Unmatched paths',
  meta: 'schlafteq.ch, today',
})
</script>

<template>
  <Panel
    :title="title"
    :meta="meta"
    flush
  >
    <template #actions>
      <a
        href="#"
        class="rounded-md px-2 py-1 text-xs font-medium text-muted transition-colors hover:bg-fill hover:text-primary"
        >Show all</a
      >
    </template>
    <ul>
      <li
        v-for="row in unmatched.slice(0, limit)"
        :key="row.path"
        class="group flex h-11 items-center gap-3 border-t border-divider px-4.5"
      >
        <span class="min-w-0 flex-1 truncate font-mono text-primary">{{ row.path }}</span>
        <span class="text-sm text-foreground tabular-nums">{{ fmt(row.hits) }}</span>
        <button
          type="button"
          class="flex h-7 cursor-pointer items-center gap-1 rounded-md px-2 text-xs font-medium text-muted transition-colors hover:bg-fill hover:text-primary"
        >
          <Icon
            name="lucide:plus"
            size="14"
          />
          Rule
        </button>
      </li>
    </ul>
  </Panel>
</template>
