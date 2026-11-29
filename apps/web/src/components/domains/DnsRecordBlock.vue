<script setup lang="ts">
import CopyButton from '@/components/app/CopyButton.vue'
import Sentence from '@/components/app/Sentence.vue'
import Icon from '@/components/Icon.vue'
import type { DnsRecord } from '@/generated'
import { recordAction, relativeName } from '@/lib/domains'
import { withCode } from '@/lib/sentence'
import { cn } from '@/lib/utils'
import { useI18n } from '@/plugins/i18n'

/**
 * One record to set, large: what to do, then Type, Name and Value with Copy. A record that
 * points elsewhere is tinted in the problem tone and names what it holds now.
 */
const props = defineProps<{ record: DnsRecord; domain: string }>()

const { t } = useI18n()
const action = computed(() => recordAction(props.record))
const tinted = computed(() => action.value !== 'add')
const value = computed(() => props.record.expected.join(' '))
const found = computed(() => props.record.found.join(', '))
</script>

<template>
  <section
    :class="
      cn(
        'rounded-panel border p-5 sm:p-7',
        tinted ? 'border-problem-text/30 bg-problem-tint' : 'border-hairline bg-card'
      )
    "
    data-testid="dns-record"
  >
    <div class="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2">
      <h2 class="text-title">{{ t(`domain.${action === 'done' ? 'add' : action}`) }}</h2>
      <span
        class="inline-flex items-center gap-2 font-semibold select-none"
        :class="tinted ? 'text-problem-text' : 'text-accent-text'"
      >
        <Icon
          :name="tinted ? 'lucide:triangle-alert' : 'lucide:hourglass'"
          size="18"
        />
        {{ t(action === 'add' ? 'domain.notFound' : action === 'remove' ? 'domain.extra' : 'domain.elsewhere') }}
      </span>
    </div>
    <Sentence
      v-if="action === 'change' || action === 'remove'"
      :segments="withCode(action === 'change' ? 'domain.changeHint' : 'domain.removeHint', { found })"
      class="mt-2"
    />
    <p
      v-if="!record.resolvers_agree"
      class="mt-2 text-muted"
    >
      {{ t('domain.disagree') }}
    </p>

    <dl class="mt-5 grid gap-3 sm:grid-cols-[8.5rem_8.5rem_minmax(0,1fr)]">
      <div class="grid gap-2 max-sm:grid-cols-[4.5rem_minmax(0,1fr)] max-sm:items-center">
        <dt class="text-sm text-muted select-none">{{ t('domain.type') }}</dt>
        <dd class="flex h-16 items-center rounded-control bg-surface px-5 text-xl font-bold max-sm:h-12">
          {{ record.type }}
        </dd>
      </div>
      <div class="grid gap-2 max-sm:grid-cols-[4.5rem_minmax(0,1fr)] max-sm:items-center">
        <dt class="text-sm text-muted select-none">{{ t('domain.name') }}</dt>
        <dd class="flex h-16 items-center truncate rounded-control bg-surface px-5 font-mono text-xl max-sm:h-12">
          {{ relativeName(record, domain) }}
        </dd>
      </div>
      <div
        v-if="action !== 'remove'"
        class="grid min-w-0 gap-2"
      >
        <dt class="text-sm text-muted select-none">{{ t('domain.value') }}</dt>
        <dd class="flex min-h-16 min-w-0 items-center gap-3 rounded-control bg-surface py-2 pr-2 pl-5">
          <span
            class="min-w-0 flex-1 font-mono text-xl break-all"
            data-testid="dns-value"
          >
            {{ value }}
          </span>
          <CopyButton
            :value="value"
            variant="accent"
          />
        </dd>
      </div>
    </dl>
  </section>
</template>
