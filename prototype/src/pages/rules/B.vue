<script setup lang="ts">
import AppShell from '~/components/app/AppShell.vue'
import PageTitle from '~/components/app/PageTitle.vue'
import UrlTester from '~/components/rules/UrlTester.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Input } from '~/components/ui/input'
import { Panel } from '~/components/ui/panel'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '~/components/ui/table'
import { bare, domain, fmt, ruleCounts, rules, rulesByHits } from '~/data/mock'

const d = domain('schlafteq.ch')
const exact = rulesByHits.filter((r) => r.kind === 'exact').slice(0, 9)
const prefixes = rules.filter((r) => r.kind === 'prefix').sort((a, b) => b.from.length - a.from.length)
const regexes = rules.filter((r) => r.kind === 'regex')
const keeps = (r: { keepPath: boolean; keepQuery: boolean }) =>
  [r.keepPath && 'path', r.keepQuery && 'query'].filter(Boolean).join(' and ')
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
    </PageTitle>
    <main class="grid min-h-0 flex-1 auto-rows-max content-start gap-5 overflow-y-auto px-shell-page-x py-6">
      <Panel title="Test a URL">
        <UrlTester layout="bar" />
      </Panel>

      <div class="grid items-start gap-5 xl:grid-cols-[minmax(0,7fr)_minmax(0,5fr)]">
        <Panel
          title="Exact paths"
          :meta="`${fmt(ruleCounts.exact)} · checked first`"
          flush
        >
          <template #actions>
            <div class="relative w-52 max-sm:hidden">
              <Icon
                name="lucide:search"
                size="15"
                class="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-muted"
              />
              <Input
                placeholder="Search"
                class="h-8 pl-8 text-sm"
                aria-label="Search exact paths"
              />
            </div>
            <Button
              variant="fill"
              size="icon"
              aria-label="Add exact path"
            >
              <Icon name="lucide:plus" />
            </Button>
          </template>
          <Table
            bare
            label="Exact paths"
            class="table-fixed"
          >
            <TableHeader>
              <TableRow>
                <TableHead class="w-[38%]">From</TableHead>
                <TableHead>To</TableHead>
                <TableHead
                  numeric
                  class="w-24"
                  >30 d</TableHead
                >
              </TableRow>
            </TableHeader>
            <TableBody>
              <TableRow
                v-for="r in exact"
                :key="r.id"
              >
                <TableCell
                  kind="subject"
                  class="truncate font-mono font-normal"
                  >{{ r.from }}</TableCell
                >
                <TableCell
                  kind="secondary"
                  class="truncate font-mono"
                  :title="r.to"
                  >{{ bare(r.to) }}</TableCell
                >
                <TableCell kind="key">{{ fmt(r.hits30) }}</TableCell>
              </TableRow>
            </TableBody>
          </Table>
          <a
            href="#"
            class="flex h-11 items-center justify-center gap-1.5 border-t border-divider text-sm font-medium text-muted transition-colors hover:bg-fill/50 hover:text-primary"
          >
            Show all {{ fmt(ruleCounts.exact) }}
            <Icon
              name="lucide:chevron-right"
              size="14"
            />
          </a>
        </Panel>

        <div class="flex flex-col gap-5">
          <Panel
            title="Prefixes"
            :meta="`${ruleCounts.prefix} · longest wins`"
            flush
          >
            <template #actions>
              <Button
                variant="fill"
                size="icon"
                aria-label="Add prefix"
              >
                <Icon name="lucide:plus" />
              </Button>
            </template>
            <ul>
              <li
                v-for="r in prefixes"
                :key="r.id"
                class="flex flex-col justify-center gap-0.5 border-t border-divider px-4.5 py-2.5"
              >
                <div class="flex items-center gap-3">
                  <span class="min-w-0 flex-1 truncate font-mono text-primary">{{ r.from }}</span>
                  <span class="text-sm text-foreground tabular-nums">{{ fmt(r.hits30) }}</span>
                </div>
                <span class="truncate font-mono text-muted">→ {{ bare(r.to) }}</span>
              </li>
            </ul>
          </Panel>

          <Panel
            title="Regex"
            :meta="`${ruleCounts.regex} · in this order`"
            flush
          >
            <template #actions>
              <Button
                variant="fill"
                size="icon"
                aria-label="Add regex rule"
              >
                <Icon name="lucide:plus" />
              </Button>
            </template>
            <ul>
              <li
                v-for="r in regexes"
                :key="r.id"
                class="flex items-center gap-2 border-t border-divider py-2.5 pr-4.5 pl-2"
              >
                <Icon
                  name="lucide:grip-vertical"
                  class="shrink-0 cursor-grab text-faint"
                />
                <div class="min-w-0 flex-1">
                  <div class="flex items-center gap-3">
                    <span class="min-w-0 flex-1 truncate font-mono text-primary">{{ r.from }}</span>
                    <span class="text-sm text-foreground tabular-nums">{{ fmt(r.hits30) }}</span>
                  </div>
                  <span class="block truncate font-mono text-muted">→ {{ bare(r.to) }}</span>
                </div>
              </li>
            </ul>
          </Panel>

          <Panel
            title="Default"
            meta="when nothing matches"
          >
            <template #actions>
              <button
                type="button"
                class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-muted hover:bg-fill hover:text-primary"
              >
                Edit
              </button>
            </template>
            <p class="truncate font-mono text-primary">{{ d.target }}</p>
            <p class="text-sm text-muted select-none">{{ d.code }}, {{ keeps(d) || 'path and query dropped' }}</p>
          </Panel>
        </div>
      </div>
    </main>
  </AppShell>
</template>
