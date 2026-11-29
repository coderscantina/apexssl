<script setup lang="ts">
import Icon from '@/components/Icon.vue'
import type { DomainSummary } from '@/generated'
import { domainStatus } from '@/lib/domains'
import { cn } from '@/lib/utils'
import { useI18n } from '@/plugins/i18n'

/** A domain's state in words, with color as the second signal. Working is a quiet check. */
const props = defineProps<{ domain: Pick<DomainSummary, 'state' | 'dns_ok'>; class?: string }>()

const { t } = useI18n()
const status = computed(() => domainStatus(props.domain))
const icon = computed(() => ({ quiet: 'lucide:check', setup: 'lucide:hourglass', problem: 'lucide:triangle-alert' })[status.value.tone])
</script>

<template>
  <span
    :class="
      cn(
        'inline-flex items-center gap-2 font-semibold',
        status.tone === 'quiet' && 'font-normal text-muted',
        status.tone === 'setup' && 'text-accent-text',
        status.tone === 'problem' && 'text-problem-text',
        props.class
      )
    "
    data-testid="domain-status"
  >
    <Icon
      :name="icon"
      size="18"
      class="shrink-0"
    />
    {{ t(`status.${status.word}`) }}
  </span>
</template>
