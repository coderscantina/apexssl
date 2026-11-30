<script setup lang="ts">
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { useClipboard } from '@vueuse/core'

import { domains } from '@/api/redirects'
import Notice from '@/components/app/Notice.vue'
import DnsRecordBlock from '@/components/domains/DnsRecordBlock.vue'
import ServerAddress from '@/components/domains/ServerAddress.vue'
import StepBar from '@/components/domains/StepBar.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { EmptyState } from '@/components/ui/empty-state'
import { Skeleton } from '@/components/ui/skeleton'
import { domainsKey, useDomain, useRoleIn } from '@/composables/useDomains'
import { dnsMessage } from '@/lib/dnsMessage'
import { certFailureKey, domainStatus, missingAddress, recordsToShow, relativeName } from '@/lib/domains'
import { describeError } from '@/lib/errors'
import { formatDateTime, formatTime } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

/** A domain's guided setup while it isn't working, and a quiet check once it is. */
const { t } = useI18n()
const route = useRoute()
const queryClient = useQueryClient()
const id = computed(() => String(route.params.id))
const query = useDomain(id)
const domain = computed(() => query.data.value)
const { canManageDomains } = useRoleIn(() => domain.value?.project_id)

const status = computed(() => (domain.value ? domainStatus(domain.value) : null))
const records = computed(() => recordsToShow(domain.value?.dns.records ?? []))
const noAddress = computed(() => missingAddress(domain.value?.dns.records ?? []))
const dnsStep = computed(() => status.value?.word === 'needsDns' || status.value?.word === 'wrongServer')
const step = computed<0 | 1 | 2>(() => (dnsStep.value ? 1 : 2))

const check = useMutation({
  mutationFn: () => domains.check(id.value),
  onSuccess: (answer) => {
    queryClient.setQueryData([...domainsKey, 'one', id.value], answer)
    void queryClient.invalidateQueries({ queryKey: [...domainsKey, 'list'] })
  },
})
const checkedAt = computed(() => {
  const at = domain.value?.dns.checked_at
  return at ? t('domain.checked', { time: formatTime(at) }) : t('domain.notChecked')
})

const { copy, copied } = useClipboard({ copiedDuring: 2000, legacy: true })
const copyMessage = () => domain.value && copy(dnsMessage(domain.value.name, records.value.open))

const certFailure = computed(() => {
  const certificate = domain.value?.certificate
  if (!certificate) return ''
  const reason = t(certFailureKey(certificate))
  return certificate.issuance_error ? reason : `${reason} ${t('domain.certLog')}`
})
const issuanceError = computed(() =>
  status.value?.word === 'certificateFailed' ? (domain.value?.certificate.issuance_error ?? null) : null
)
</script>

<template>
  <div class="mx-auto max-w-4xl">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <RouterLink
        :to="{ name: 'domains' }"
        class="inline-flex items-center gap-2 font-semibold text-muted hover:text-primary"
      >
        <Icon name="lucide:arrow-left" />
        {{ t('domain.back') }}
      </RouterLink>
      <div
        v-if="domain"
        class="flex flex-wrap gap-1"
      >
        <Button
          as-child
          variant="ghost"
        >
          <RouterLink :to="{ name: 'domain-stats', params: { id: domain.id } }">
            <Icon name="lucide:chart-column" />
            {{ t('stats.open') }}
          </RouterLink>
        </Button>
        <Button
          as-child
          variant="ghost"
        >
          <RouterLink :to="{ name: 'rules-domain', params: { domainId: domain.id } }">
            <Icon name="lucide:signpost" />
            {{ t('domain.rules') }}
          </RouterLink>
        </Button>
        <Button
          as-child
          variant="ghost"
        >
          <RouterLink :to="{ name: 'domain-settings', params: { id: domain.id } }">
            <Icon name="lucide:sliders-horizontal" />
            {{ t('domain.settings') }}
          </RouterLink>
        </Button>
      </div>
    </div>

    <EmptyState
      v-if="query.error.value"
      class="mt-10"
      icon="lucide:circle-alert"
      tone="error"
      :title="describeError(query.error.value)"
    />

    <div
      v-else-if="!domain || !status"
      class="mt-12 grid gap-6"
      aria-hidden="true"
    >
      <Skeleton class="h-2 w-full" />
      <Skeleton class="h-16 w-3/4" />
      <Skeleton class="h-40 w-full" />
    </div>

    <template v-else-if="status.word === 'working'">
      <h1 class="page-title mt-10 break-words">{{ domain.name }}</h1>
      <p class="mt-5 flex items-center gap-2 text-lg text-muted">
        <Icon
          name="lucide:check"
          size="20"
        />
        {{ t('status.working') }}
      </p>
      <p class="mt-2 text-muted">{{ t('domain.activeLead') }}</p>
      <p
        v-if="domain.certificate.not_after"
        class="mt-1 text-muted"
      >
        {{ t('domain.certificateUntil', { date: formatDateTime(domain.certificate.not_after) }) }}
      </p>
    </template>

    <template v-else>
      <StepBar
        :current="step"
        class="mt-8"
      />
      <h1 class="page-title mt-12 break-words">
        {{
          dnsStep
            ? t('domain.pointTitle', { domain: domain.name })
            : status.word === 'gettingCertificate'
              ? t('domain.issuingTitle', { domain: domain.name })
              : t('domain.certFailedTitle', { domain: domain.name })
        }}
      </h1>
      <p class="mt-5 max-w-prose text-lg text-muted">
        {{
          dnsStep
            ? t('domain.pointLead', { domain: domain.name })
            : status.word === 'gettingCertificate'
              ? t('domain.issuingLead')
              : certFailure
        }}
      </p>
    </template>

    <template v-if="domain && status">
      <Notice
        v-if="domain.transfer_pending && canManageDomains"
        class="mt-8"
        :message="t('domain.transferPending', { domain: domain.name })"
      />

      <ServerAddress
        v-if="noAddress"
        class="mt-10"
      />

      <template v-else-if="status.word !== 'working'">
        <section
          class="mt-10 flex flex-wrap items-center gap-x-6 gap-y-3 rounded-panel bg-card px-5 py-4 sm:px-7"
          aria-live="polite"
          data-testid="live-check"
        >
          <span
            class="size-2.5 shrink-0 rounded-full"
            :class="status.tone === 'problem' ? 'bg-problem' : 'bg-accent'"
            aria-hidden="true"
          />
          <p class="min-w-0 flex-1 basis-60 text-xl font-bold">
            {{
              check.isPending.value
                ? t('domain.checking')
                : dnsStep
                  ? t('domain.waiting', {
                      count: records.open.length,
                      total: records.open.length + records.done.length,
                    })
                  : t(`status.${status.word}`)
            }}
          </p>
          <span class="text-muted tabular-nums select-none">{{ checkedAt }}</span>
          <Button
            v-if="canManageDomains"
            :loading="check.isPending.value"
            @click="check.mutate()"
          >
            <Icon name="lucide:refresh-cw" />
            {{ t('actions.checkNow') }}
          </Button>
        </section>
        <Notice
          v-if="check.error.value"
          class="mt-4"
          :message="describeError(check.error.value, { rate_limited: 'errors.checkedJustNow' })"
        />
        <section
          v-if="issuanceError"
          class="mt-5 rounded-panel bg-card px-5 py-4 sm:px-7"
          data-testid="issuance-error"
        >
          <p class="flex items-center gap-2 font-semibold text-problem-text select-none">
            <Icon
              name="lucide:triangle-alert"
              size="18"
            />
            {{ t('domain.caddySaid', { time: formatDateTime(issuanceError.failed_at) }) }}
          </p>
          <p class="mt-2 font-mono text-sm break-words">{{ issuanceError.message }}</p>
        </section>

        <template v-if="dnsStep">
          <DnsRecordBlock
            v-for="record in records.open"
            :key="`${record.type}-${record.name}`"
            :record="record"
            :domain="domain.name"
            class="mt-5"
          />
          <ul
            v-if="records.done.length > 0"
            class="mt-5 divide-y divide-hairline rounded-panel bg-card"
          >
            <li
              v-for="record in records.done"
              :key="`${record.type}-${record.name}`"
              class="flex flex-wrap items-center gap-x-4 gap-y-1 px-5 py-4 sm:px-7"
              data-testid="dns-done"
            >
              <span class="grid size-8 place-items-center rounded-full bg-accent text-accent-foreground">
                <Icon
                  name="lucide:check"
                  size="18"
                />
              </span>
              <span class="font-semibold">
                {{ t('domain.done', { type: record.type, name: relativeName(record, domain.name) }) }}
              </span>
              <span class="min-w-0 font-mono text-sm break-all text-muted">{{ record.found.join(', ') }}</span>
            </li>
          </ul>

          <div
            v-if="records.open.length > 0"
            class="mt-10 flex flex-wrap items-center justify-between gap-4 border-t border-hairline pt-8"
          >
            <p class="text-muted">{{ t('domain.messageLead') }}</p>
            <Button @click="copyMessage">
              <Icon :name="copied ? 'lucide:check' : 'lucide:send'" />
              {{ copied ? t('domain.messageCopied') : t('domain.copyMessage') }}
            </Button>
          </div>
        </template>
      </template>
    </template>
  </div>
</template>
