<script setup lang="ts">
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import type { DomainSummary } from '@/generated'
import { domainStatus } from '@/lib/domains'
import { cn } from '@/lib/utils'
import { useI18n } from '@/plugins/i18n'

/** One open problem as a color block with one action: setup to finish in fuchsia, broken in amber. */
const props = defineProps<{ domain: DomainSummary }>()

const { t } = useI18n()
const status = computed(() => domainStatus(props.domain))
const copy = computed(() => {
  if (status.value.word === 'certificateFailed') return { title: 'home.certTitle', body: 'home.certBody', action: 'home.certAction' } as const
  if (status.value.tone === 'problem') return { title: 'home.wrongTitle', body: 'home.wrongBody', action: 'home.wrongAction' } as const
  return { title: 'home.setupTitle', body: 'home.setupBody', action: 'home.setupAction' } as const
})
const setup = computed(() => status.value.tone === 'setup')
</script>

<template>
  <section
    :class="
      cn(
        'flex flex-col rounded-panel p-7',
        setup ? 'bg-accent text-accent-foreground' : 'bg-problem text-problem-foreground'
      )
    "
    data-testid="needs-you"
  >
    <p class="flex items-center gap-2 font-semibold select-none">
      <Icon
        :name="setup ? 'lucide:hourglass' : 'lucide:triangle-alert'"
        size="18"
      />
      {{ t(setup ? 'home.setupLabel' : 'home.problemLabel') }}
    </p>
    <h2 class="mt-3 text-[1.75rem] leading-tight break-words">{{ t(copy.title, { domain: domain.name }) }}</h2>
    <p class="mt-3">{{ t(copy.body) }}</p>
    <div class="mt-auto pt-6">
      <Button
        as-child
        :variant="setup ? 'on-accent' : 'on-problem'"
      >
        <RouterLink :to="{ name: 'domain', params: { id: domain.id } }">
          {{ t(copy.action) }}
          <Icon name="lucide:arrow-right" />
        </RouterLink>
      </Button>
    </div>
  </section>
</template>
