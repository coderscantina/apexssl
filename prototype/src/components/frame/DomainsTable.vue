<script setup lang="ts">
import Sparkline from '~/components/domain/Sparkline.vue'
import { Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableNone, TableRow } from '~/components/ui/table'
import { bare, fmt, project, projects, roleLabel, statusReason, sum, today, type Domain } from '~/data/mock'
import { initials } from '~/lib/utils'

import DomainState from './DomainState.vue'
import Mark from './Mark.vue'

/**
 * The domains table of the round 2 shell. `grouped` puts a project row (with its subtotal in the
 * Today column) over each project's domains; `showProject` names the project per row instead.
 * The `expand` slot renders under the row named by `expanded`, full width.
 */
const props = defineProps<{ domains: Domain[]; grouped?: boolean; showProject?: boolean; expanded?: string }>()

const columns = computed(() => (props.showProject ? 8 : 7))
const groups = computed(() =>
  props.grouped
    ? projects.map((p) => ({ project: p, domains: props.domains.filter((d) => d.project === p.id) })).filter((g) => g.domains.length)
    : [{ project: undefined, domains: props.domains }]
)
const total = computed(() => sum(props.domains.map(today)))
</script>

<template>
  <Table
    label="Domains"
    class="[--table-row:44px] max-lg:min-w-[880px] [&_td:not(:first-child)]:border-l-0"
  >
    <TableHeader>
      <TableRow>
        <TableHead>Domain</TableHead>
        <TableHead v-if="showProject">Project</TableHead>
        <TableHead>Status</TableHead>
        <TableHead>Redirects to</TableHead>
        <TableHead numeric>Code</TableHead>
        <TableHead numeric>Rules</TableHead>
        <TableHead>30 days</TableHead>
        <TableHead numeric>Today</TableHead>
      </TableRow>
    </TableHeader>
    <TableBody>
      <template
        v-for="g in groups"
        :key="g.project?.id ?? 'all'"
      >
        <tr
          v-if="g.project"
          class="border-b border-divider bg-fill/60"
        >
          <th
            scope="colgroup"
            :colspan="columns - 1"
            class="h-9 px-4 text-left font-normal"
          >
            <span class="flex items-center gap-2">
              <Mark :label="initials(g.project.name).slice(0, 1)" />
              <span class="text-sm font-semibold text-primary">{{ g.project.name }}</span>
              <span class="text-xs text-muted">{{ roleLabel[g.project.role] }} · {{ g.domains.length }} {{ g.domains.length === 1 ? 'domain' : 'domains' }}</span>
            </span>
          </th>
          <td class="h-9 px-4 text-right text-xs text-muted tabular-nums">
            <TableNone v-if="!sum(g.domains.map(today))" />
            <template v-else>{{ fmt(sum(g.domains.map(today))) }}</template>
          </td>
        </tr>
        <template
          v-for="d in g.domains"
          :key="d.name"
        >
          <TableRow
            class="cursor-pointer"
            :data-state="d.name === expanded ? 'selected' : undefined"
          >
            <TableCell
              kind="subject"
              class="py-1 whitespace-nowrap"
              >{{ d.name }}</TableCell
            >
            <TableCell
              v-if="showProject"
              kind="secondary"
              class="py-1 whitespace-nowrap"
              >{{ project(d.project).name }}</TableCell
            >
            <TableCell
              class="w-[24%] max-w-0 py-1"
              :title="statusReason[d.status]"
            >
              <DomainState
                :status="d.status"
                reason
              />
            </TableCell>
            <TableCell
              kind="secondary"
              class="max-w-0 py-1"
              :class="showProject ? 'w-[20%]' : 'w-[26%]'"
              :title="d.target"
            >
              <span class="block truncate font-mono">{{ bare(d.target) }}</span>
            </TableCell>
            <TableCell
              kind="numeric"
              class="w-16 py-1"
              >{{ d.code }}</TableCell
            >
            <TableCell
              kind="numeric"
              class="w-20 py-1"
            >
              <TableNone v-if="!d.rules" />
              <template v-else>{{ fmt(d.rules) }}</template>
            </TableCell>
            <TableCell class="w-36 py-1">
              <Sparkline
                :values="d.daily"
                :width="112"
                :height="22"
                :area="5"
              />
            </TableCell>
            <TableCell
              kind="key"
              class="w-24 py-1 font-semibold"
            >
              <TableNone v-if="!today(d)" />
              <template v-else>{{ fmt(today(d)) }}</template>
            </TableCell>
          </TableRow>
          <tr
            v-if="d.name === expanded && $slots.expand"
            class="border-b border-divider bg-fill/40"
          >
            <td
              :colspan="columns"
              class="px-4 pt-4 pb-5"
            >
              <slot
                name="expand"
                :domain="d"
              />
            </td>
          </tr>
        </template>
      </template>
    </TableBody>
    <TableFooter>
      <TableRow>
        <TableCell
          :colspan="columns - 1"
          kind="secondary"
          >Total today, until 14:00</TableCell
        >
        <TableCell
          kind="key"
          class="font-semibold"
          >{{ fmt(total) }}</TableCell
        >
      </TableRow>
    </TableFooter>
  </Table>
</template>
