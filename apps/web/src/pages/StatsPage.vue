<script setup lang="ts">
import RuleSheet from '@/components/rules/RuleSheet.vue'
import Icon from '@/components/Icon.vue'
import PageHeader from '@/components/app/PageHeader.vue'
import RangeControl from '@/components/stats/RangeControl.vue'
import StatsA from '@/components/stats/StatsA.vue'
import StatsB from '@/components/stats/StatsB.vue'
import { EmptyState } from '@/components/ui/empty-state'
import { Skeleton } from '@/components/ui/skeleton'
import { useStatsView } from '@/composables/useDomainStats'
import { useDomain, useRoleIn } from '@/composables/useDomains'
import { describeError } from '@/lib/errors'
import { useReviewVariant } from '@/lib/reviewVariant'
import { useI18n } from '@/plugins/i18n'

/** One domain's visits over time, its busiest rules, and the links that found no rule. */
const { t } = useI18n()
const route = useRoute()
const id = computed(() => String(route.params.id))
const query = useDomain(id)
const domain = computed(() => query.data.value)
const { canEdit } = useRoleIn(() => domain.value?.project_id)
const view = useStatsView(id)
const variant = useReviewVariant()

const adding = ref(false)
const startPath = ref<string | null>(null)
function addRule(path: string) {
  startPath.value = path
  adding.value = true
}
</script>

<template>
  <div>
    <RouterLink
      :to="domain ? { name: 'domain', params: { id: domain.id } } : { name: 'domains' }"
      class="inline-flex items-center gap-2 font-semibold text-muted hover:text-primary"
    >
      <Icon name="lucide:arrow-left" />
      {{ domain?.name ?? t('domain.back') }}
    </RouterLink>

    <EmptyState
      v-if="query.error.value"
      class="mt-10"
      icon="lucide:circle-alert"
      tone="error"
      :title="describeError(query.error.value)"
    />
    <Skeleton
      v-else-if="!domain"
      class="mt-10 h-16 w-3/4"
    />
    <template v-else>
      <PageHeader
        class="mt-10"
        :title="t('stats.title', { domain: domain.name })"
      >
        <RangeControl v-model="view.days.value" />
      </PageHeader>
      <StatsB
        v-if="variant === 'b'"
        :view="view"
        :domain="domain"
        :can-edit="canEdit"
        @rule="addRule"
      />
      <StatsA
        v-else
        :view="view"
        :domain="domain"
        :can-edit="canEdit"
        @rule="addRule"
      />
      <RuleSheet
        v-model:open="adding"
        :domain-id="domain.id"
        :rule="null"
        :start-path="startPath"
      />
    </template>
  </div>
</template>
