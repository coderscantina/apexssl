<script setup lang="ts">
import { useInfiniteQuery } from '@tanstack/vue-query'

import { admin } from '@/api/projects'
import InstanceLogA from '@/components/activity/InstanceLogA.vue'
import InstanceLogB from '@/components/activity/InstanceLogB.vue'
import PageHeader from '@/components/app/PageHeader.vue'
import SettingsFrame from '@/components/app/SettingsFrame.vue'
import { Button } from '@/components/ui/button'
import { EmptyState } from '@/components/ui/empty-state'
import { useReviewVariant } from '@/lib/reviewVariant'
import { useI18n } from '@/plugins/i18n'

/** What happened outside the projects: people, projects, sign-ins and the instance settings. */
const { t } = useI18n()
const variant = useReviewVariant()

const log = useInfiniteQuery({
  queryKey: ['admin', 'audit'],
  queryFn: ({ pageParam }) => admin.audit(pageParam),
  initialPageParam: undefined as string | undefined,
  getNextPageParam: (page) => page.next_cursor ?? undefined,
})
const entries = computed(() => log.data.value?.pages.flatMap((page) => page.items))
</script>

<template>
  <SettingsFrame>
    <PageHeader
      :title="t('instance.title')"
      :lead="t('instance.lead')"
    />
    <EmptyState
      v-if="entries?.length === 0"
      class="mt-10"
      icon="lucide:history"
      :title="t('instance.empty')"
    />
    <div
      v-else
      class="mt-10"
    >
      <InstanceLogB
        v-if="variant === 'b'"
        :entries="entries"
      />
      <InstanceLogA
        v-else
        :entries="entries"
      />
      <div
        v-if="log.hasNextPage.value"
        class="mt-6 flex justify-center"
      >
        <Button
          :loading="log.isFetchingNextPage.value"
          @click="log.fetchNextPage()"
        >
          {{ t('actions.loadMore') }}
        </Button>
      </div>
    </div>
  </SettingsFrame>
</template>
