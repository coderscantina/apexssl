<script setup lang="ts">
import { useQueries } from '@tanstack/vue-query'

import { domains as domainsApi } from '@/api/redirects'
import ListCard from '@/components/app/ListCard.vue'
import ListRow from '@/components/app/ListRow.vue'
import PageHeader from '@/components/app/PageHeader.vue'
import DomainRows from '@/components/domains/DomainRows.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { EmptyState } from '@/components/ui/empty-state'
import { Input } from '@/components/ui/input'
import { domainsKey, useDomainList } from '@/composables/useDomains'
import { useScope } from '@/composables/useScope'
import { atLeast } from '@/lib/roles'
import { useI18n } from '@/plugins/i18n'

/** Every domain of the picked project (or all), with the transfers its owners see. */
const { t } = useI18n()
const { projects, project } = useScope()
const { domains, query } = useDomainList()

const search = ref('')
const shown = computed(() => {
  const needle = search.value.trim().toLowerCase()
  return needle ? domains.value.filter((domain) => domain.name.includes(needle)) : domains.value
})

/** Projects whose transfers the caller sees: the owned ones in scope. */
const owned = computed(() =>
  (project.value ? [project.value] : projects.value).filter((item) => atLeast(item.role, 'manager'))
)
const canAdd = computed(() => owned.value.length > 0)

const transferQueries = useQueries({
  queries: computed(() =>
    owned.value.map((item) => ({
      queryKey: [...domainsKey, 'transfers', item.id],
      queryFn: () => domainsApi.transfers(item.id),
      select: (page: Awaited<ReturnType<typeof domainsApi.transfers>>) =>
        page.items.map((transfer) => ({ ...transfer, projectId: item.id })),
    }))
  ),
})
const transfers = computed(() => transferQueries.value.flatMap((result) => result.data ?? []))
</script>

<template>
  <div>
    <PageHeader :title="t('domains.title')">
      <Button
        v-if="canAdd"
        as-child
        variant="accent"
        size="lg"
      >
        <RouterLink :to="{ name: 'add-domain' }">
          <Icon name="lucide:plus" />
          {{ t('domains.add') }}
        </RouterLink>
      </Button>
    </PageHeader>

    <div
      v-if="domains.length > 5"
      class="relative mt-10 max-w-md"
    >
      <Icon
        name="lucide:search"
        size="18"
        class="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-muted"
      />
      <Input
        v-model="search"
        type="search"
        :aria-label="t('domains.search')"
        :placeholder="t('domains.search')"
        class="pl-11 text-base"
      />
    </div>

    <EmptyState
      v-if="query.data.value && domains.length === 0"
      class="mt-10"
      icon="lucide:globe"
      :title="t('home.nothingYetTitle')"
      :description="canAdd ? t('home.emptyLead') : t('home.nothingYetLead')"
    />
    <EmptyState
      v-else-if="query.data.value && shown.length === 0"
      class="mt-6"
      icon="lucide:search-x"
      :title="t('domains.noMatch', { q: search.trim() })"
    />
    <DomainRows
      v-else
      :class="domains.length > 5 ? 'mt-6' : 'mt-10'"
      :domains="query.data.value ? shown : undefined"
      :show-project="project === null"
    />

    <template v-if="transfers.length > 0">
      <h2 class="mt-14 text-[2rem] leading-none">{{ t('domains.transfers.title') }}</h2>
      <ListCard
        class="mt-5"
        :label="t('domains.transfers.title')"
      >
        <ListRow
          v-for="transfer in transfers"
          :key="transfer.id"
          data-testid="transfer-row"
        >
          <div class="min-w-0 flex-1 basis-64">
            <p class="truncate text-xl leading-tight font-semibold">{{ transfer.domain_name }}</p>
            <p class="text-muted">
              {{ t(transfer.direction === 'incoming' ? 'domains.transfers.incoming' : 'domains.transfers.outgoing') }}
            </p>
          </div>
          <Button
            v-if="transfer.direction === 'incoming'"
            as-child
          >
            <RouterLink :to="{ name: 'transfer', params: { projectId: transfer.projectId, id: transfer.id } }">
              {{ t('domains.transfers.show') }}
              <Icon name="lucide:arrow-right" />
            </RouterLink>
          </Button>
        </ListRow>
      </ListCard>
    </template>
  </div>
</template>
