<script setup lang="ts">
import { Table, TableBody, TableCell, TableGroupRow, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import TableLoadingRow from '@/components/ui/TableLoadingRow.vue'
import { byDay, useAuditText } from '@/composables/useAuditText'
import type { AuditEntry } from '@/generated'
import { formatDateTime, formatTime } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

/** The instance log, variant A: the Activity table with what changed under each entry. */
const props = defineProps<{ entries: AuditEntry[] | undefined }>()
const { t } = useI18n()
const { actor, what, changes } = useAuditText()
const days = computed(() => byDay(props.entries ?? []))
</script>

<template>
  <Table
    class="text-base"
    :label="t('instance.title')"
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
        v-if="!entries"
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
            class="align-top tabular-nums whitespace-nowrap not-first:border-l-0"
            :title="formatDateTime(entry.at)"
          >
            {{ formatTime(entry.at) }}
          </TableCell>
          <TableCell
            kind="subject"
            class="align-top break-words not-first:border-l-0"
          >
            {{ actor(entry) }}
          </TableCell>
          <TableCell class="align-top break-words not-first:border-l-0">
            {{ what(entry) }}
            <span
              v-for="change in changes(entry)"
              :key="change.field"
              class="mt-0.5 block text-muted"
            >
              {{ change.field }}: {{ change.before }} → <span class="text-primary">{{ change.after }}</span>
            </span>
          </TableCell>
        </TableRow>
      </template>
    </TableBody>
  </Table>
</template>
