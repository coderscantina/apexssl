<script setup lang="ts">
import AppShell from '~/components/app/AppShell.vue'
import PageTitle from '~/components/app/PageTitle.vue'
import AuditPanel from '~/components/blocks/AuditPanel.vue'
import StatStrip from '~/components/blocks/StatStrip.vue'
import UnmatchedPanel from '~/components/blocks/UnmatchedPanel.vue'
import DomainStatus from '~/components/domain/DomainStatus.vue'
import Sparkline from '~/components/domain/Sparkline.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableNone, TableRow } from '~/components/ui/table'
import { fmt, fmtCompact, projectDomains, statusReason, sum, today } from '~/data/mock'

const list = projectDomains('gesundheitshaus')
const hitsToday = sum(list.map(today))
const hits30 = sum(list.map((d) => sum(d.daily)))
const rules = sum(list.map((d) => d.rules))
</script>

<template>
  <AppShell :crumbs="['Domains']">
    <PageTitle
      title="Domains"
      :context="`${list.length} domains`"
    >
      <Button variant="fill">
        <Icon name="lucide:upload" />
        Import
      </Button>
      <Button variant="accent">
        <Icon name="lucide:plus" />
        Add domain
      </Button>
    </PageTitle>
    <main class="grid min-h-0 flex-1 auto-rows-max content-start gap-6 overflow-y-auto px-shell-page-x py-6">
      <StatStrip
        :items="[
          { value: fmt(hitsToday), label: 'Hits today', detail: 'until 14:00' },
          { value: fmtCompact(hits30), label: 'Hits, 30 days' },
          { value: fmt(rules), label: 'Rules' },
          { value: '133', label: 'Unmatched today', detail: '1.9%' },
        ]"
      />
      <Table label="Domains">
        <TableHeader>
          <TableRow>
            <TableHead>Domain</TableHead>
            <TableHead>Status</TableHead>
            <TableHead>Redirects to</TableHead>
            <TableHead numeric>Rules</TableHead>
            <TableHead>30 days</TableHead>
            <TableHead numeric>Today</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow
            v-for="d in list"
            :key="d.name"
            class="cursor-pointer"
          >
            <TableCell kind="subject">{{ d.name }}</TableCell>
            <TableCell class="w-72">
              <div class="flex min-w-0 flex-col">
                <DomainStatus :status="d.status" />
                <span
                  v-if="statusReason[d.status]"
                  class="truncate text-xs text-muted"
                  >{{ statusReason[d.status] }}</span
                >
              </div>
            </TableCell>
            <TableCell
              kind="secondary"
              class="w-[34%] max-w-0"
            >
              <span class="block truncate font-mono">{{ d.target }}</span>
            </TableCell>
            <TableCell kind="numeric">
              <TableNone v-if="!d.rules" />
              <template v-else>{{ fmt(d.rules) }}</template>
            </TableCell>
            <TableCell class="w-36">
              <Sparkline :values="d.daily" />
            </TableCell>
            <TableCell
              kind="key"
              class="w-28 font-semibold"
            >
              <TableNone v-if="!today(d)" />
              <template v-else>{{ fmt(today(d)) }}</template>
            </TableCell>
          </TableRow>
        </TableBody>
      </Table>
      <div class="grid gap-6 xl:grid-cols-2">
        <UnmatchedPanel />
        <AuditPanel />
      </div>
    </main>
  </AppShell>
</template>
