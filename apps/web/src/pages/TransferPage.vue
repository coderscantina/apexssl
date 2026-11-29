<script setup lang="ts">
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'

import { domains } from '@/api/redirects'
import Notice from '@/components/app/Notice.vue'
import DnsRecordBlock from '@/components/domains/DnsRecordBlock.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { EmptyState } from '@/components/ui/empty-state'
import { Skeleton } from '@/components/ui/skeleton'
import { domainsKey } from '@/composables/useDomains'
import { useScope } from '@/composables/useScope'
import { describeError } from '@/lib/errors'
import { formatTime } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

/** Claiming a domain another project holds: the TXT record that proves control, checked live. */
const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const queryClient = useQueryClient()
const { projects } = useScope()
const projectId = computed(() => String(route.params.projectId))
const id = computed(() => String(route.params.id))
const projectName = computed(() => projects.value.find((item) => item.id === projectId.value)?.name ?? '')

const list = useQuery({
  queryKey: computed(() => [...domainsKey, 'transfers', projectId.value]),
  queryFn: () => domains.transfers(projectId.value),
  refetchInterval: 10_000,
})
const transfer = computed(() => list.data.value?.items.find((item) => item.id === id.value))

async function moved(domainId: string) {
  await queryClient.invalidateQueries({ queryKey: domainsKey })
  await router.replace({ name: 'domain', params: { id: domainId } })
}

const check = useMutation({
  mutationFn: () => domains.checkTransfer(projectId.value, id.value),
  onSuccess: (answer) => {
    if (answer.domain) void moved(answer.domain.id)
    else void queryClient.invalidateQueries({ queryKey: [...domainsKey, 'transfers', projectId.value] })
  },
})
const cancel = useMutation({
  mutationFn: () => domains.cancelTransfer(projectId.value, id.value),
  onSuccess: async () => {
    await queryClient.invalidateQueries({ queryKey: domainsKey })
    await router.replace({ name: 'domains' })
  },
})
</script>

<template>
  <div class="mx-auto max-w-4xl">
    <RouterLink
      :to="{ name: 'domains' }"
      class="inline-flex items-center gap-2 font-semibold text-muted hover:text-primary"
    >
      <Icon name="lucide:arrow-left" />
      {{ t('domain.back') }}
    </RouterLink>

    <div
      v-if="list.isLoading.value"
      class="mt-12 grid gap-6"
      aria-hidden="true"
    >
      <Skeleton class="h-16 w-3/4" />
      <Skeleton class="h-40 w-full" />
    </div>
    <EmptyState
      v-else-if="!transfer"
      class="mt-10"
      icon="lucide:circle-alert"
      :title="list.error.value ? describeError(list.error.value) : t('transfer.gone')"
    />
    <template v-else>
      <h1 class="page-title mt-10 break-words">{{ t('transfer.title', { domain: transfer.domain_name }) }}</h1>
      <p class="mt-5 max-w-prose text-lg text-muted">
        {{ t('transfer.lead', { domain: transfer.domain_name, project: projectName }) }}
      </p>
      <section
        class="mt-10 flex flex-wrap items-center gap-x-6 gap-y-3 rounded-panel bg-card px-5 py-4 sm:px-7"
        aria-live="polite"
      >
        <span
          class="size-2.5 shrink-0 rounded-full bg-accent"
          aria-hidden="true"
        />
        <p class="min-w-0 flex-1 basis-60 text-xl font-bold">{{ t('transfer.waiting') }}</p>
        <span class="text-muted tabular-nums select-none">
          {{ transfer.checked_at ? t('domain.checked', { time: formatTime(transfer.checked_at) }) : t('domain.notChecked') }}
        </span>
        <Button
          :loading="check.isPending.value"
          @click="check.mutate()"
        >
          <Icon name="lucide:refresh-cw" />
          {{ t('actions.checkNow') }}
        </Button>
      </section>
      <Notice
        v-if="check.error.value || cancel.error.value"
        class="mt-4"
        :message="describeError(check.error.value ?? cancel.error.value, { rate_limited: 'errors.checkedJustNow' })"
      />
      <DnsRecordBlock
        v-if="transfer.record"
        class="mt-5"
        :record="transfer.record"
        :domain="transfer.domain_name"
      />
      <Button
        variant="ghost"
        class="mt-8"
        :loading="cancel.isPending.value"
        @click="cancel.mutate()"
      >
        {{ t('transfer.cancel') }}
      </Button>
    </template>
  </div>
</template>
