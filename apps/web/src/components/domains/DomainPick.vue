<script setup lang="ts">
import ListCard from '@/components/app/ListCard.vue'
import StatusWord from '@/components/domains/StatusWord.vue'
import Icon from '@/components/Icon.vue'
import { EmptyState } from '@/components/ui/empty-state'
import { useDomainList } from '@/composables/useDomains'
import { type MessageKey, useI18n } from '@/plugins/i18n'

/**
 * Asks which domain a per-domain page should show, as large rows that open `to` with the
 * domain's id as `domainId`. With only one domain there is nothing to ask: it opens that one.
 */
const props = defineProps<{ to: string; title: MessageKey; body: MessageKey }>()

const { t, tc } = useI18n()
const router = useRouter()
const { domains: list, query } = useDomainList()
watch(
  list,
  (items) => {
    const only = items.length === 1 ? items[0] : undefined
    if (only) void router.replace({ name: props.to, params: { domainId: only.id } })
  },
  { immediate: true }
)
</script>

<template>
  <div>
    <h1 class="page-title">{{ t(title) }}</h1>
    <p class="mt-4 text-lg text-muted">{{ t(body) }}</p>
    <EmptyState
      v-if="query.data.value && list.length === 0"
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
          :to="{ name: to, params: { domainId: item.id } }"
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
</template>
