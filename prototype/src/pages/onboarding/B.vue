<script setup lang="ts">
import AppShell from '~/components/app/AppShell.vue'
import PageTitle from '~/components/app/PageTitle.vue'
import DomainStatus from '~/components/domain/DomainStatus.vue'
import Sparkline from '~/components/domain/Sparkline.vue'
import DnsSetup from '~/components/domain/DnsSetup.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Input } from '~/components/ui/input'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableNone, TableRow } from '~/components/ui/table'
import { fmt, projectDomains, today } from '~/data/mock'

const list = projectDomains('gesundheitshaus')
</script>

<template>
  <AppShell :crumbs="['Domains']">
    <PageTitle
      title="Domains"
      :context="`${list.length} domains`"
    />
    <main class="grid min-h-0 flex-1 auto-rows-max content-start gap-5 overflow-y-auto px-shell-page-x py-6">
      <form
        class="flex items-center gap-2"
        @submit.prevent
      >
        <div class="relative max-w-md flex-1">
          <Icon
            name="lucide:globe"
            class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-muted"
          />
          <Input
            placeholder="example.com"
            class="h-10 pl-9 text-sm"
            aria-label="Domain to add"
          />
        </div>
        <Button
          variant="accent"
          size="lg"
          class="h-10"
          >Add domain</Button
        >
      </form>
      <Table label="Domains">
        <TableHeader>
          <TableRow>
            <TableHead>Domain</TableHead>
            <TableHead>Status</TableHead>
            <TableHead>Redirects to</TableHead>
            <TableHead>30 days</TableHead>
            <TableHead numeric>Today</TableHead>
            <TableHead class="w-12"><span class="sr-only">Open</span></TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <template
            v-for="d in list"
            :key="d.name"
          >
            <TableRow
              class="cursor-pointer"
              :data-state="d.status !== 'active' ? 'selected' : undefined"
            >
              <TableCell kind="subject">{{ d.name }}</TableCell>
              <TableCell><DomainStatus :status="d.status" /></TableCell>
              <TableCell
                kind="secondary"
                class="w-[34%] max-w-0"
              >
                <span class="block truncate font-mono">{{ d.target }}</span>
              </TableCell>
              <TableCell class="w-36"><Sparkline :values="d.daily" /></TableCell>
              <TableCell
                kind="key"
                class="w-28 font-semibold"
              >
                <TableNone v-if="!today(d)" />
                <template v-else>{{ fmt(today(d)) }}</template>
              </TableCell>
              <TableCell class="w-12 px-2 text-muted">
                <Icon :name="d.status === 'active' ? 'lucide:chevron-right' : 'lucide:chevron-down'" />
              </TableCell>
            </TableRow>
            <tr
              v-if="d.status !== 'active'"
              class="border-b border-divider bg-fill/40"
            >
              <td
                colspan="6"
                class="px-4 pt-4 pb-5"
              >
                <DnsSetup />
              </td>
            </tr>
          </template>
        </TableBody>
      </Table>
    </main>
  </AppShell>
</template>
