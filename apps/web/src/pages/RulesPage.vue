<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'

import { rules as rulesApi } from '@/api/redirects'
import ListCard from '@/components/app/ListCard.vue'
import Icon from '@/components/Icon.vue'
import DefaultTarget from '@/components/rules/DefaultTarget.vue'
import ImportSheet from '@/components/rules/ImportSheet.vue'
import RuleList from '@/components/rules/RuleList.vue'
import RuleSheet from '@/components/rules/RuleSheet.vue'
import RulesGrid from '@/components/rules/RulesGrid.vue'
import UnmatchedPanel from '@/components/rules/UnmatchedPanel.vue'
import UrlTester from '@/components/rules/UrlTester.vue'
import StatusWord from '@/components/domains/StatusWord.vue'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { EmptyState } from '@/components/ui/empty-state'
import { Input } from '@/components/ui/input'
import { segmentedItem, segmentedTrack } from '@/components/ui/segmented'
import { Skeleton } from '@/components/ui/skeleton'
import { useDomain, useDomainList, useRoleIn } from '@/composables/useDomains'
import { useDomainStats } from '@/composables/useDomainStats'
import type { Rule, RuleKind } from '@/generated'
import { domainStatus } from '@/lib/domains'
import { describeError } from '@/lib/errors'
import { kindLabels } from '@/lib/rules'
import { useI18n } from '@/plugins/i18n'

/**
 * One domain's rules: the default as a sentence, "Try a link", the rules as sentences busiest
 * first, and the dense grid for bulk work (`?view=grid`). Without a domain in the path it asks
 * for one, or opens the only one there is.
 */
const { t, tc } = useI18n()
const route = useRoute()
const router = useRouter()

const domainId = computed(() => (typeof route.params.domainId === 'string' ? route.params.domainId : ''))
const { domains: list, query: listQuery } = useDomainList()
watch(
  [domainId, list],
  ([id, items]) => {
    const only = items.length === 1 ? items[0] : undefined
    if (!id && only) void router.replace({ name: 'rules-domain', params: { domainId: only.id } })
  },
  { immediate: true }
)

const domainQuery = useDomain(domainId)
const domain = computed(() => (domainId.value ? domainQuery.data.value : undefined))
const { canEdit } = useRoleIn(() => domain.value?.project_id)

const rulesQuery = useQuery({
  queryKey: computed(() => ['rules', domainId.value]),
  queryFn: () => rulesApi.list(domainId.value),
  enabled: computed(() => domainId.value !== ''),
})
const allRules = computed(() => rulesQuery.data.value ?? [])
const { unmatched } = useDomainStats(domainId)

const kinds: readonly RuleKind[] = ['exact', 'prefix', 'regex']
const kind = ref<RuleKind | null>(null)
/** Search can open a domain's rules with `?q=` already filled in. */
const search = ref(typeof route.query.q === 'string' ? route.query.q : '')
const countOf = (of: RuleKind | null) => allRules.value.filter((rule) => !of || rule.kind === of).length
const shown = computed(() => {
  const needle = search.value.trim().toLowerCase()
  return allRules.value.filter(
    (rule) =>
      (!kind.value || rule.kind === kind.value) &&
      (!needle || rule.source.toLowerCase().includes(needle) || rule.target.toLowerCase().includes(needle))
  )
})

const grid = computed(() => route.query.view === 'grid')
const unsaved = ref(0)
function setView(toGrid: boolean) {
  if (toGrid === grid.value) return
  if (!toGrid && unsaved.value > 0 && !window.confirm(t('rules.grid.leave'))) return
  void router.replace({ query: toGrid ? { view: 'grid' } : {} })
}

const matched = ref<string | null>(null)
const editing = ref(false)
const editRule = shallowRef<Rule | null>(null)
const startPath = ref<string | null>(null)
function openRule(rule: Rule | null, path: string | null = null) {
  editRule.value = rule
  startPath.value = path
  editing.value = true
}
const importing = ref(false)
</script>

<template>
  <div v-if="!domainId">
    <h1 class="page-title">{{ t('rules.pickTitle') }}</h1>
    <p class="mt-4 text-lg text-muted">{{ t('rules.pickBody') }}</p>
    <EmptyState
      v-if="listQuery.data.value && list.length === 0"
      class="mt-10"
      icon="lucide:globe"
      :title="t('rules.noDomains')"
      :description="t('rules.noDomainsBody')"
    />
    <ListCard
      v-else
      class="mt-10"
    >
      <li
        v-for="item in list"
        :key="item.id"
      >
        <RouterLink
          :to="{ name: 'rules-domain', params: { domainId: item.id } }"
          class="flex flex-wrap items-center gap-x-6 gap-y-1 px-5 py-5 transition-colors hover:bg-fill/50 sm:px-7"
        >
          <span class="min-w-0 flex-1 basis-48 truncate text-xl font-semibold">{{ item.name }}</span>
          <StatusWord :domain="item" />
          <span class="text-muted tabular-nums">{{ tc('rules.count', item.rule_count, { count: item.rule_count.toLocaleString('en') }) }}</span>
          <Icon
            name="lucide:chevron-right"
            size="20"
            class="text-muted max-sm:hidden"
          />
        </RouterLink>
      </li>
    </ListCard>
  </div>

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
        v-if="domainStatus(domain).word !== 'working'"
        :to="{ name: 'domain', params: { id: domain.id } }"
      >
        <StatusWord :domain="domain" />
      </RouterLink>
    </div>
    <DefaultTarget
      class="mt-4"
      :domain="domain"
      :can-edit="canEdit"
    />
    <p
      v-if="!canEdit"
      class="mt-2 text-muted"
    >
      {{ t('rules.readOnly') }}
    </p>

    <UrlTester
      v-model:matched="matched"
      class="mt-10"
      :domain-id="domain.id"
      :domain-name="domain.name"
      :rules="allRules"
    />

    <div class="mt-10 flex flex-wrap items-center gap-3">
      <div class="relative min-w-0 flex-1 basis-60 lg:max-w-sm">
        <Icon
          name="lucide:search"
          size="18"
          class="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-muted"
        />
        <Input
          v-model="search"
          type="search"
          :aria-label="t('rules.search')"
          :placeholder="t('rules.search')"
          class="pl-11 text-base"
        />
      </div>
      <div
        role="radiogroup"
        :aria-label="t('rules.filter')"
        :class="segmentedTrack"
      >
        <button
          v-for="option in [null, ...kinds]"
          :key="option ?? 'all'"
          type="button"
          role="radio"
          :aria-checked="kind === option"
          :class="segmentedItem({ size: 'md' })"
          @click="kind = option"
        >
          {{ option ? t(kindLabels[option]) : t('rules.kinds.all') }}
          <span class="font-normal tabular-nums">{{ countOf(option) }}</span>
        </button>
      </div>
      <div class="ml-auto flex items-center gap-2">
        <div
          role="radiogroup"
          :aria-label="t('rules.views.label')"
          :class="segmentedTrack"
        >
          <button
            type="button"
            role="radio"
            :aria-checked="!grid"
            :aria-label="t('rules.views.list')"
            :title="t('rules.views.list')"
            :class="segmentedItem({ size: 'md' })"
            @click="setView(false)"
          >
            <Icon
              name="lucide:text"
              size="18"
            />
          </button>
          <button
            type="button"
            role="radio"
            :aria-checked="grid"
            :aria-label="t('rules.views.grid')"
            :title="t('rules.views.grid')"
            :class="segmentedItem({ size: 'md' })"
            @click="setView(true)"
          >
            <Icon
              name="lucide:table"
              size="18"
            />
          </button>
        </div>
        <DropdownMenu>
          <DropdownMenuTrigger as-child>
            <Button
              size="icon"
              :aria-label="t('rules.more')"
            >
              <Icon name="lucide:ellipsis" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent
            align="end"
            class="min-w-52"
          >
            <DropdownMenuItem
              v-if="canEdit"
              class="h-control gap-3 px-3 text-base"
              @select="importing = true"
            >
              <Icon name="lucide:file-up" />
              {{ t('rules.import') }}
            </DropdownMenuItem>
            <DropdownMenuItem
              as-child
              class="h-control gap-3 px-3 text-base"
            >
              <a
                :href="rulesApi.exportUrl(domain.id)"
                :download="`${domain.name}-rules.csv`"
              >
                <Icon name="lucide:file-down" />
                {{ t('rules.export') }}
              </a>
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
        <Button
          v-if="canEdit && !grid"
          variant="accent"
          @click="openRule(null)"
        >
          <Icon name="lucide:plus" />
          {{ t('rules.add') }}
        </Button>
      </div>
    </div>

    <RulesGrid
      v-if="grid"
      v-model:unsaved="unsaved"
      class="mt-5"
      :domain-id="domain.id"
      :rules="allRules"
      :can-edit="canEdit"
      :kind="kind"
      :search="search"
    />
    <div
      v-else
      class="mt-5 grid items-start gap-5"
      :class="unmatched.length > 0 && 'lg:grid-cols-[minmax(0,1fr)_22rem]'"
    >
      <div
        v-if="rulesQuery.isLoading.value"
        class="grid gap-3"
        aria-hidden="true"
      >
        <Skeleton
          v-for="i in 4"
          :key="i"
          class="h-20 w-full"
        />
      </div>
      <RuleList
        v-else
        :rules="shown"
        :total="allRules.length"
        :matched="matched"
        :can-edit="canEdit"
        @open="openRule"
      />
      <UnmatchedPanel
        v-if="unmatched.length > 0"
        :paths="unmatched"
        :can-edit="canEdit"
        @rule="(path) => openRule(null, path)"
      />
    </div>

    <RuleSheet
      v-model:open="editing"
      :domain-id="domain.id"
      :rule="editRule"
      :start-path="startPath"
    />
    <ImportSheet
      v-model:open="importing"
      :domain-id="domain.id"
      :domain-name="domain.name"
    />
  </div>
</template>
