<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import { statusLabel, statusReason, type DomainStatus } from '~/data/mock'

/**
 * A domain's state. Active is a quiet check, the word only for screen readers. Anything else is
 * a dot in the state's tone plus the word in full ink, and the reason under it when `reason`.
 */
defineProps<{ status: DomainStatus; reason?: boolean }>()

const dot: Record<Exclude<DomainStatus, 'active'>, string> = {
  'pending-dns': 'bg-status-pending',
  invalid: 'bg-destructive',
  issuing: 'bg-muted',
}
</script>

<template>
  <span
    v-if="status === 'active'"
    class="inline-flex align-middle text-muted"
  >
    <Icon
      name="lucide:check"
      size="16"
    />
    <span class="sr-only">{{ statusLabel.active }}</span>
  </span>
  <span
    v-else
    class="block min-w-0"
  >
    <span class="flex min-w-0 items-center gap-2 font-medium text-primary">
      <span
        class="size-2 shrink-0 rounded-full"
        :class="dot[status]"
        aria-hidden="true"
      />
      <span class="truncate">{{ statusLabel[status] }}</span>
    </span>
    <span
      v-if="reason && statusReason[status]"
      class="block truncate pl-4 text-xs text-muted"
      >{{ statusReason[status] }}</span
    >
  </span>
</template>
