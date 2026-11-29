<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import { statusLabel, type DomainStatus } from '~/data/mock'
import type { IconName } from '~/lib/icons'

/**
 * A domain's state in words. Active is quiet: a check, the word only for screen readers.
 * Everything else needs the user and says so with icon, word and tone.
 */
const props = defineProps<{ status: DomainStatus; size?: 'sm' | 'md' }>()

const look: Record<DomainStatus, { icon: IconName; tone: string }> = {
  active: { icon: 'lucide:check', tone: 'text-status-up' },
  'pending-dns': { icon: 'lucide:clock-alert', tone: 'text-warning dark:text-status-pending' },
  invalid: { icon: 'lucide:circle-alert', tone: 'text-destructive' },
  issuing: { icon: 'lucide:loader-circle', tone: 'text-muted' },
}
const current = computed(() => look[props.status])
</script>

<template>
  <span
    class="inline-flex min-w-0 items-center gap-1.5 align-middle font-medium"
    :class="[current.tone, size === 'sm' ? 'text-xs' : 'text-sm']"
  >
    <Icon
      :name="current.icon"
      :size="size === 'sm' ? 14 : 16"
      class="shrink-0"
      :class="status === 'issuing' && 'motion-safe:animate-spin'"
    />
    <span
      class="truncate"
      :class="status === 'active' && 'sr-only'"
      >{{ statusLabel[status] }}</span
    >
  </span>
</template>
