<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'

import { rules as rulesApi } from '@/api/redirects'
import Sentence from '@/components/app/Sentence.vue'
import DomainPick from '@/components/domains/DomainPick.vue'
import Icon from '@/components/Icon.vue'
import RuleSheet from '@/components/rules/RuleSheet.vue'
import UrlTester from '@/components/rules/UrlTester.vue'
import { Button } from '@/components/ui/button'
import { EmptyState } from '@/components/ui/empty-state'
import { Skeleton } from '@/components/ui/skeleton'
import { useDomain, useRoleIn } from '@/composables/useDomains'
import type { TestResult } from '@/generated'
import { describeError } from '@/lib/errors'
import { ruleSentence } from '@/lib/rules'
import { useI18n } from '@/plugins/i18n'

/**
 * "Try a link" for one domain: where a link goes and why, then the rule that sent it, which
 * editors can change right here, or for a link no rule catches, a rule to add for it.
 */
const { t } = useI18n()
const route = useRoute()

const domainId = computed(() => (typeof route.params.domainId === 'string' ? route.params.domainId : ''))
const domainQuery = useDomain(domainId)
const domain = computed(() => (domainId.value ? domainQuery.data.value : undefined))
const { canEdit } = useRoleIn(() => domain.value?.project_id)

const rulesQuery = useQuery({
  queryKey: computed(() => ['rules', domainId.value]),
  queryFn: () => rulesApi.list(domainId.value),
  enabled: computed(() => domainId.value !== ''),
})
const allRules = computed(() => rulesQuery.data.value ?? [])

const result = shallowRef<TestResult | null>(null)
const rule = computed(() => allRules.value.find(({ id }) => id === result.value?.rule_id) ?? null)
const editing = ref(false)
</script>

<template>
  <DomainPick
    v-if="!domainId"
    to="try-domain"
    title="tryPage.pickTitle"
    body="tryPage.pickBody"
  />

  <EmptyState
    v-else-if="domainQuery.error.value"
    icon="lucide:circle-alert"
    tone="error"
    :title="describeError(domainQuery.error.value)"
  />

  <div
    v-else-if="!domain"
    class="grid gap-6"
    aria-hidden="true"
  >
    <Skeleton class="h-16 w-1/2" />
    <Skeleton class="h-56 w-full" />
  </div>

  <div v-else>
    <div class="flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
      <h1 class="page-title min-w-0 break-words">{{ domain.name }}</h1>
      <RouterLink
        :to="{ name: 'rules-domain', params: { domainId: domain.id } }"
        class="inline-flex items-center gap-2 text-lg font-semibold hover:underline"
      >
        {{ t('tryPage.allRules') }}
        <Icon name="lucide:arrow-right" />
      </RouterLink>
    </div>

    <UrlTester
      v-model:result="result"
      class="mt-8"
      :domain-id="domain.id"
      :domain-name="domain.name"
      :rules="allRules"
    />

    <section
      v-if="result && (rule || canEdit)"
      class="mt-5 flex flex-wrap items-center gap-x-6 gap-y-4 rounded-panel border border-hairline bg-card px-5 py-5 sm:px-7"
      data-testid="tester-rule"
    >
      <div class="min-w-0 flex-1 basis-72">
        <p class="text-sm font-semibold text-muted select-none">
          {{ rule ? t('tryPage.usedRule') : t('tryPage.noRule') }}
        </p>
        <Sentence
          v-if="rule"
          class="mt-1 text-lg text-muted"
          :segments="ruleSentence(rule)"
        />
        <p
          v-else
          class="mt-1 text-lg"
        >
          {{ t('tryPage.noRuleBody', { path: result.normalized_path }) }}
        </p>
      </div>
      <Button
        v-if="canEdit"
        :variant="rule ? 'default' : 'accent'"
        @click="editing = true"
      >
        <Icon :name="rule ? 'lucide:pencil' : 'lucide:plus'" />
        {{ rule ? t('tryPage.change') : t('tryPage.add') }}
      </Button>
    </section>

    <RuleSheet
      v-model:open="editing"
      :domain-id="domain.id"
      :rule="rule"
      :start-path="rule ? null : (result?.normalized_path ?? null)"
    />
  </div>
</template>
