<script setup lang="ts">
import { useInfiniteQuery } from '@tanstack/vue-query'

import { projects } from '@/api/projects'
import PageHeader from '@/components/app/PageHeader.vue'
import SettingsFrame from '@/components/app/SettingsFrame.vue'
import { Button } from '@/components/ui/button'
import { EmptyState } from '@/components/ui/empty-state'
import { Table, TableBody, TableCell, TableGroupRow, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import TableLoadingRow from '@/components/ui/TableLoadingRow.vue'
import { useScope } from '@/composables/useScope'
import type { AuditEntry } from '@/generated'
import { dayKey, formatDateTime, formatDay, formatTime } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

const { t, te } = useI18n()
const { project, canManage } = useScope()
const projectId = computed(() => project.value?.id ?? '')

const log = useInfiniteQuery({
  queryKey: computed(() => ['projects', projectId.value, 'audit']),
  queryFn: ({ pageParam }) => projects.audit(projectId.value, pageParam),
  initialPageParam: undefined as string | undefined,
  getNextPageParam: (page) => page.next_cursor ?? undefined,
  enabled: computed(() => projectId.value !== '' && canManage.value),
})

/** Entries newest first, with a day heading wherever the day changes. */
const days = computed(() => {
  const groups: { day: string; label: string; entries: AuditEntry[] }[] = []
  for (const entry of log.data.value?.pages.flatMap((page) => page.items) ?? []) {
    const day = dayKey(entry.at)
    const last = groups.at(-1)
    if (last?.day === day) last.entries.push(entry)
    else groups.push({ day, label: formatDay(entry.at), entries: [entry] })
  }
  return groups
})

function actor(entry: AuditEntry): string {
  if (entry.actor.kind === 'cli') return t('activity.actors.cli')
  if (entry.actor.kind === 'system') return t('activity.actors.system')
  return entry.actor.name
}

function what(entry: AuditEntry): string {
  const key = `activity.actions.${entry.action.replaceAll('.', '_')}`
  return te(key)
    ? t(key, { target: entry.target.label })
    : t('activity.actions.other', { action: entry.action, target: entry.target.label })
}
</script>

<template>
  <SettingsFrame
    project
    :fallback-title="t('settings.activity')"
  >
    <PageHeader :title="t('activity.title', { project: project?.name ?? '' })" />

    <EmptyState
      v-if="log.isSuccess.value && days.length === 0"
      class="mt-10"
      icon="lucide:history"
      :title="t('activity.empty')"
    />
    <template v-else>
      <div class="mt-10">
        <Table
          class="text-base"
          :label="t('settings.activity')"
        >
          <TableHeader>
            <TableRow class="hover:bg-transparent">
              <TableHead class="w-28">{{ t('activity.time') }}</TableHead>
              <TableHead class="w-48 max-sm:w-32">{{ t('activity.who') }}</TableHead>
              <TableHead>{{ t('activity.what') }}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableLoadingRow
              v-if="log.isPending.value"
              :rows="6"
            />
            <template
              v-for="group in days"
              :key="group.day"
            >
              <TableGroupRow :colspan="3">{{ group.label }}</TableGroupRow>
              <TableRow
                v-for="entry in group.entries"
                :key="entry.id"
                data-testid="audit-row"
              >
                <TableCell
                  kind="secondary"
                  class="tabular-nums whitespace-nowrap not-first:border-l-0"
                  :title="formatDateTime(entry.at)"
                >
                  {{ formatTime(entry.at) }}
                </TableCell>
                <TableCell
                  kind="subject"
                  class="break-words not-first:border-l-0"
                >
                  {{ actor(entry) }}
                </TableCell>
                <TableCell class="break-words not-first:border-l-0">{{ what(entry) }}</TableCell>
              </TableRow>
            </template>
          </TableBody>
        </Table>
      </div>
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
    </template>
  </SettingsFrame>
</template>
