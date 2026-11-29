<script setup lang="ts">
import AppShell from '~/components/app/AppShell.vue'
import PageTitle from '~/components/app/PageTitle.vue'
import RuleKind from '~/components/rules/RuleKind.vue'
import RulesToolbar from '~/components/rules/RulesToolbar.vue'
import UrlTester from '~/components/rules/UrlTester.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Input } from '~/components/ui/input'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableNone, TableRow } from '~/components/ui/table'
import { domain, fmt, onHost, rules, rulesByHits } from '~/data/mock'

const d = domain('schlafteq.ch')
const rows = rulesByHits.slice(0, 16)
const editing = '/schlafexperte/wien'
</script>

<template>
  <AppShell :crumbs="['Domains', 'schlafteq.ch', 'Rules']">
    <PageTitle
      title="Rules"
      :context="`${fmt(rules.length)} on schlafteq.ch`"
    >
      <Button variant="fill">
        <Icon name="lucide:upload" />
        Import
        <Icon
          name="lucide:chevron-down"
          class="-mr-1 text-muted"
        />
      </Button>
      <Button variant="fill">
        <Icon name="lucide:download" />
        Export CSV
      </Button>
      <Button variant="accent">
        <Icon name="lucide:plus" />
        Add rule
      </Button>
    </PageTitle>
    <div class="flex min-h-0 flex-1 max-lg:flex-col max-lg:overflow-y-auto">
      <main class="grid min-h-0 min-w-0 flex-1 auto-rows-max content-start gap-4 px-shell-page-x py-6 max-lg:flex-none lg:overflow-y-auto">
        <RulesToolbar>
          <span class="ml-auto text-sm text-muted select-none">Busiest first</span>
        </RulesToolbar>
        <Table
          label="Rules"
          class="min-w-[760px] table-fixed"
        >
          <TableHeader>
            <TableRow>
              <TableHead class="w-20">Type</TableHead>
              <TableHead class="w-[26%]">From</TableHead>
              <TableHead>To <span class="font-normal">schlafteq.com</span></TableHead>
              <TableHead
                numeric
                class="w-16"
                >Code</TableHead
              >
              <TableHead class="w-32">Keeps</TableHead>
              <TableHead
                numeric
                class="w-28"
                >Hits, 30 d</TableHead
              >
            </TableRow>
          </TableHeader>
          <TableBody>
            <template
              v-for="r in rows"
              :key="r.id"
            >
              <tr
                v-if="r.from === editing"
                class="border-b border-b-divider bg-fill/60"
              >
                <td class="h-14 px-4"><RuleKind :kind="r.kind" /></td>
                <td class="px-2">
                  <Input
                    :model-value="r.from"
                    class="h-9 font-mono"
                    aria-label="From"
                  />
                </td>
                <td class="px-2">
                  <Input
                    :model-value="r.to"
                    class="h-9 border-ring font-mono"
                    aria-label="To"
                  />
                </td>
                <td class="px-2 text-right">
                  <button
                    type="button"
                    class="inline-flex h-9 items-center gap-1 rounded-md bg-input pr-2 pl-3 text-sm text-primary shadow-sm"
                  >
                    301
                    <Icon
                      name="lucide:chevron-down"
                      size="14"
                      class="text-muted"
                    />
                  </button>
                </td>
                <td
                  colspan="2"
                  class="px-4"
                >
                  <div class="flex items-center justify-end gap-2">
                    <Button
                      variant="ghost"
                      size="sm"
                      >Cancel</Button
                    >
                    <Button
                      variant="accent"
                      size="sm"
                      >Save</Button
                    >
                  </div>
                </td>
              </tr>
              <TableRow v-else>
                <TableCell><RuleKind :kind="r.kind" /></TableCell>
                <TableCell
                  kind="subject"
                  class="truncate"
                >
                  <span class="block truncate font-mono font-normal">{{ r.from }}</span>
                </TableCell>
                <TableCell
                  kind="secondary"
                  class="truncate"
                >
                  <span
                    class="block truncate font-mono"
                    :title="r.to"
                    >{{ onHost(r.to, 'schlafteq.com') }}</span
                  >
                </TableCell>
                <TableCell kind="numeric">{{ r.code }}</TableCell>
                <TableCell
                  kind="secondary"
                  class="whitespace-nowrap"
                >
                  <TableNone v-if="!r.keepPath && !r.keepQuery" />
                  <template v-else>{{ [r.keepPath && 'Path', r.keepQuery && 'Query'].filter(Boolean).join(', ') }}</template>
                </TableCell>
                <TableCell kind="key">{{ fmt(r.hits30) }}</TableCell
                >
              </TableRow>
            </template>
          </TableBody>
        </Table>
      </main>
      <aside
        aria-label="Test a URL"
        class="flex shrink-0 flex-col gap-5 border-hairline lg:overflow-y-auto bg-card px-5 py-5 lg:w-[340px] lg:border-l"
      >
        <h2 class="text-[1.0625rem] font-semibold text-primary select-none">Test a URL</h2>
        <UrlTester />
        <div class="mt-auto rounded-control border border-hairline p-3.5">
          <div class="flex items-center justify-between select-none">
            <p class="text-sm font-medium text-primary">Default target</p>
            <button
              type="button"
              class="cursor-pointer rounded-md px-2 py-0.5 text-xs font-medium text-muted hover:bg-fill hover:text-primary"
            >
              Edit
            </button>
          </div>
          <p class="mt-1 truncate font-mono text-primary">{{ d.target }}</p>
          <p class="text-sm text-muted select-none">301 · path and query dropped</p>
        </div>
      </aside>
    </div>
  </AppShell>
</template>
