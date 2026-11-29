<script setup lang="ts">
import PageTitle from '~/components/app/PageTitle.vue'
import TopShell from '~/components/app/TopShell.vue'
import DomainStatus from '~/components/domain/DomainStatus.vue'
import Sparkline from '~/components/domain/Sparkline.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { segmentedItem, segmentedTrack } from '~/components/ui/segmented'
import { Table, TableBody, TableCell, TableFooter, TableGroupRow, TableHead, TableHeader, TableNone, TableRow } from '~/components/ui/table'
import { domains, fmt, projectDomains, projects, roleLabel, statusReason, sum, today } from '~/data/mock'

const groups = projects.map((p) => ({ project: p, domains: projectDomains(p.id) }))
const attention = domains.filter((d) => d.status !== 'active').length
const total = sum(domains.map(today))
</script>

<template>
  <TopShell active="Domains">
    <PageTitle
      title="All domains"
      :context="`${domains.length} domains in ${projects.length} projects`"
    >
      <div
        :class="segmentedTrack"
        role="radiogroup"
        aria-label="Show"
      >
        <button
          type="button"
          role="radio"
          aria-checked="true"
          :class="segmentedItem({ size: 'md' })"
        >
          All
        </button>
        <button
          type="button"
          role="radio"
          aria-checked="false"
          :class="segmentedItem({ size: 'md' })"
        >
          Needs attention <span class="tabular-nums">{{ attention }}</span>
        </button>
      </div>
      <Button variant="accent">
        <Icon name="lucide:plus" />
        Add domain
      </Button>
    </PageTitle>
    <main class="min-h-0 flex-1 overflow-y-auto px-shell-page-x py-6 [--table-row:40px]">
      <Table label="All domains">
        <TableHeader>
          <TableRow>
            <TableHead>Domain</TableHead>
            <TableHead>Status</TableHead>
            <TableHead>Redirects to</TableHead>
            <TableHead numeric>Code</TableHead>
            <TableHead>Keeps</TableHead>
            <TableHead numeric>Rules</TableHead>
            <TableHead>30 days</TableHead>
            <TableHead numeric>Today</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <template
            v-for="g in groups"
            :key="g.project.id"
          >
            <TableGroupRow :colspan="8">
              <span class="text-primary">{{ g.project.name }}</span>
              <span class="font-normal"> · {{ roleLabel[g.project.role] }}</span>
            </TableGroupRow>
            <TableRow
              v-for="d in g.domains"
              :key="d.name"
              class="cursor-pointer"
            >
              <TableCell
                kind="subject"
                class="py-1"
                >{{ d.name }}</TableCell
              >
              <TableCell class="py-1">
                <DomainStatus :status="d.status" />
                <span
                  v-if="statusReason[d.status]"
                  class="sr-only"
                  >{{ statusReason[d.status] }}</span
                >
              </TableCell>
              <TableCell
                kind="secondary"
                class="w-[30%] max-w-0 py-1"
              >
                <span class="block truncate font-mono">{{ d.target }}</span>
              </TableCell>
              <TableCell
                kind="numeric"
                class="py-1"
                >{{ d.code }}</TableCell
              >
              <TableCell
                kind="secondary"
                class="py-1 whitespace-nowrap"
              >
                <TableNone v-if="!d.keepPath && !d.keepQuery" />
                <template v-else>{{ [d.keepPath && 'Path', d.keepQuery && 'Query'].filter(Boolean).join(', ') }}</template>
              </TableCell>
              <TableCell
                kind="numeric"
                class="py-1"
              >
                <TableNone v-if="!d.rules" />
                <template v-else>{{ fmt(d.rules) }}</template>
              </TableCell>
              <TableCell class="w-32 py-1">
                <Sparkline
                  :values="d.daily"
                  :width="96"
                  :height="22"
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
          </template>
        </TableBody>
        <TableFooter>
          <TableRow>
            <TableCell
              :colspan="7"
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
    </main>
  </TopShell>
</template>
