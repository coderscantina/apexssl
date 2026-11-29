<script setup lang="ts">
import Icon from '~/components/Icon.vue'

/** The command palette trigger: a filled field with the shortcut hint, as in V1Per's top bar. */
defineProps<{ placeholder?: string }>()
</script>

<template>
  <button
    type="button"
    class="flex h-8 w-full cursor-pointer items-center gap-2 rounded-[9px] border border-hairline bg-surface pr-1.5 pl-2.5 text-[0.8125rem] text-muted transition-colors hover:bg-fill"
  >
    <Icon
      name="lucide:search"
      size="15"
      class="shrink-0"
    />
    <span class="min-w-0 flex-1 truncate text-left">{{ placeholder ?? 'Jump to a domain or rule' }}</span>
    <kbd class="shrink-0 rounded-sm bg-fill-strong px-1 py-0.5 font-sans text-2xs">⌘K</kbd>
  </button>
</template>
