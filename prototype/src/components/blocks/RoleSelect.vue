<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import { roleLabel, type Role } from '~/data/mock'

/** A filled select trigger for a member's role. Owners of the project can change it. */
defineProps<{ role: Role; disabled?: boolean }>()
</script>

<template>
  <button
    type="button"
    class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md bg-fill pr-2 pl-3 text-sm text-primary transition-colors hover:bg-fill-strong disabled:cursor-default disabled:bg-transparent disabled:pl-0 select-none"
    :disabled="disabled"
  >
    {{ roleLabel[role] }}
    <Icon
      v-if="!disabled"
      name="lucide:chevron-down"
      size="14"
      class="text-muted"
    />
  </button>
</template>
