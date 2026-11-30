<script setup lang="ts">
import AddDomainBlock from '@/components/domains/AddDomainBlock.vue'
import DomainRows from '@/components/domains/DomainRows.vue'
import NeedsYouBlock from '@/components/domains/NeedsYouBlock.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { useDomainList } from '@/composables/useDomains'
import { useScope } from '@/composables/useScope'
import { useSession } from '@/composables/useSession'
import { needsYou } from '@/lib/domains'
import { atLeast } from '@/lib/roles'
import { useI18n } from '@/plugins/i18n'

/** What needs the user first, then every domain with its visits. */
const { t, tc, te } = useI18n()
const { isAdmin } = useSession()
const { projects, project, isLoading: scopeLoading } = useScope()
const { domains, query } = useDomainList()

/** At most this many blocks; the rest are a link to Domains. */
const MAX_BLOCKS = 5

const needs = computed(() => domains.value.filter(needsYou))
const canAdd = computed(() =>
  project.value ? atLeast(project.value.role, 'manager') : projects.value.some((item) => atLeast(item.role, 'manager'))
)
const heading = computed(() => {
  const count = needs.value.length
  const word = `home.words.${count}`
  return tc('home.needs', count, { count: te(word) ? t(word) : count.toLocaleString('en') })
})
const visitsToday = computed(() => domains.value.reduce((sum, domain) => sum + domain.hits_today, 0))
const ready = computed(() => !scopeLoading.value && query.data.value !== undefined)
</script>

<template>
  <div v-if="!scopeLoading && projects.length === 0 && isAdmin">
    <h1 class="page-title">{{ t('home.noProjectTitle') }}</h1>
    <p class="mt-4 max-w-prose text-lg text-muted">{{ t('home.noProjectLead') }}</p>
    <Button
      as-child
      variant="accent"
      size="lg"
      class="mt-8"
    >
      <RouterLink :to="{ name: 'settings-projects' }">
        <Icon name="lucide:folder-plus" />
        {{ t('home.noProjectAction') }}
      </RouterLink>
    </Button>
  </div>

  <div v-else-if="ready && domains.length === 0">
    <h1 class="page-title">{{ t(canAdd ? 'home.emptyTitle' : 'home.nothingYetTitle') }}</h1>
    <p class="mt-4 max-w-prose text-lg text-muted">{{ t(canAdd ? 'home.emptyLead' : 'home.nothingYetLead') }}</p>
    <AddDomainBlock
      v-if="canAdd"
      class="mt-10 max-w-xl"
    />
  </div>

  <div v-else>
    <h1
      v-if="ready"
      class="page-title"
    >
      {{ heading }}
    </h1>
    <Skeleton
      v-else
      class="h-16 w-full max-w-2xl"
    />

    <div
      v-if="ready && (needs.length > 0 || canAdd)"
      class="mt-10 grid gap-5 md:grid-cols-2 lg:grid-cols-3"
    >
      <NeedsYouBlock
        v-for="domain in needs.slice(0, MAX_BLOCKS)"
        :key="domain.id"
        :domain="domain"
      />
      <AddDomainBlock v-if="canAdd" />
    </div>
    <RouterLink
      v-if="needs.length > MAX_BLOCKS"
      :to="{ name: 'domains' }"
      class="mt-4 inline-flex items-center gap-2 font-semibold hover:underline"
    >
      {{ t('home.more', { count: needs.length - MAX_BLOCKS }) }}
      <Icon name="lucide:arrow-right" />
    </RouterLink>

    <div class="mt-16 flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2">
      <h2 class="text-[2rem] leading-none">{{ t('home.yourDomains') }}</h2>
      <p
        v-if="ready"
        class="text-muted"
      >
        <span class="text-xl font-bold text-primary tabular-nums">{{ visitsToday.toLocaleString('en') }}</span>
        {{ t('home.visitsToday') }}
      </p>
    </div>
    <DomainRows
      class="mt-5"
      :domains="ready ? domains : undefined"
      :show-project="project === null"
    />
  </div>
</template>
