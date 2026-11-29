<script setup lang="ts">
import Icon from '~/components/Icon.vue'

/** One step of the scope breadcrumb: an optional tile, the name, and the switcher chevron. */
defineProps<{ label: string; meta?: string }>()
</script>

<template>
  <button
    type="button"
    class="flex h-8 min-w-0 cursor-pointer items-center gap-2 rounded-md px-1.5 text-sm font-medium text-primary transition-colors hover:bg-fill"
  >
    <slot />
    <span class="truncate">{{ label }}</span>
    <span
      v-if="meta"
      class="shrink-0 text-xs font-normal text-muted max-sm:hidden"
      >{{ meta }}</span
    >
    <Icon
      name="lucide:chevrons-up-down"
      size="14"
      class="shrink-0 text-muted"
    />
  </button>
</template>
