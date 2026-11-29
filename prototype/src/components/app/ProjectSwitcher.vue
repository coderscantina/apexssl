<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import { project, projectDomains } from '~/data/mock'
import { initials } from '~/lib/utils'

const props = defineProps<{ projectId: string }>()
const current = computed(() => project(props.projectId))
const count = computed(() => projectDomains(props.projectId).length)
</script>

<template>
  <button
    type="button"
    class="flex h-[52px] w-full cursor-pointer items-center gap-3 rounded-control bg-fill pr-2.5 pl-2 text-left transition-colors hover:bg-fill-strong"
  >
    <span class="grid size-9 shrink-0 place-items-center rounded-lg bg-card text-[0.8125rem] font-semibold text-primary">
      {{ initials(current.name) }}
    </span>
    <span class="min-w-0 flex-1">
      <span class="block truncate text-sm font-semibold text-primary">{{ current.name }}</span>
      <span class="block truncate text-xs text-muted">{{ count }} domains</span>
    </span>
    <Icon
      name="lucide:chevrons-up-down"
      size="15"
      class="shrink-0 text-muted"
    />
  </button>
</template>
