<script setup lang="ts">
import AppShell from '~/components/app/AppShell.vue'
import DomainStatus from '~/components/domain/DomainStatus.vue'
import HitsChart from '~/components/domain/HitsChart.vue'
import CopyButton from '~/components/CopyButton.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Panel } from '~/components/ui/panel'
import { TableMeter } from '~/components/ui/table'
import { domain, fmt, fmtCompact, instance, projectDomains, ruleCounts, rulesByHits, statusLabel, sum, today } from '~/data/mock'

const list = projectDomains('gesundheitshaus')
const selected = domain('schlafteq.ch')
const top = rulesByHits.slice(0, 5)
const topMax = top[0]?.hits30 ?? 1
const kindLabel = { exact: 'Exact', prefix: 'Prefix', regex: 'Regex' } as const
</script>

<template>
  <AppShell :crumbs="['Domains', selected.name]">
    <div class="flex min-h-0 flex-1 max-lg:flex-col">
      <section
        aria-label="Domains"
        class="flex shrink-0 flex-col border-hairline lg:w-[320px] lg:border-r"
      >
        <div class="flex h-16 shrink-0 items-center gap-2 border-b border-hairline pr-3 pl-5 select-none">
          <h1 class="text-[1.0625rem] font-semibold text-primary">Domains</h1>
          <span class="text-sm text-muted tabular-nums">· {{ list.length }}</span>
          <Button
            variant="accent"
            size="sm"
            class="ml-auto"
          >
            <Icon name="lucide:plus" />
            Add
          </Button>
        </div>
        <ul class="flex flex-col gap-0.5 p-2 select-none">
          <li
            v-for="d in list"
            :key="d.name"
          >
            <a
              href="#"
              class="flex h-[60px] items-center gap-3 rounded-control px-3 transition-colors"
              :class="d.name === selected.name ? 'bg-fill-strong' : 'hover:bg-fill'"
            >
              <span class="min-w-0 flex-1">
                <span class="block truncate text-sm font-medium text-primary">{{ d.name }}</span>
                <span
                  v-if="d.status === 'active'"
                  class="block truncate text-xs text-muted tabular-nums"
                  >{{ fmt(today(d)) }} hits today · {{ d.rules ? `${fmt(d.rules)} rules` : 'default only' }}</span
                >
                <DomainStatus
                  v-else
                  :status="d.status"
                  size="sm"
                />
              </span>
              <DomainStatus
                v-if="d.status === 'active'"
                :status="d.status"
              />
            </a>
          </li>
        </ul>
      </section>

      <section
        aria-label="schlafteq.ch"
        class="flex min-h-0 min-w-0 flex-1 flex-col"
      >
        <div class="flex min-h-16 shrink-0 flex-wrap items-center gap-x-3 gap-y-2 border-b border-hairline px-shell-page-x py-3 select-none">
          <h2 class="text-[1.0625rem] font-semibold text-primary">{{ selected.name }}</h2>
          <DomainStatus :status="selected.status" />
          <span class="sr-only">{{ statusLabel[selected.status] }}</span>
          <div class="ml-auto flex items-center gap-2">
            <Button variant="fill">
              <Icon name="lucide:flask-conical" />
              Test a URL
            </Button>
            <Button variant="fill">
              <Icon name="lucide:list-tree" />
              Edit rules
            </Button>
          </div>
        </div>
        <div class="grid min-h-0 flex-1 auto-rows-max gap-5 overflow-y-auto px-shell-page-x py-6 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
          <Panel
            title="Traffic"
            meta="30 days"
            class="xl:col-span-2"
          >
            <template #actions>
              <dl class="flex items-baseline gap-6 pr-1.5 select-none">
                <div class="flex flex-col items-end">
                  <dd class="text-[1.0625rem] font-semibold text-primary tabular-nums">{{ fmt(today(selected)) }}</dd>
                  <dt class="text-xs text-muted">Today</dt>
                </div>
                <div class="flex flex-col items-end">
                  <dd class="text-[1.0625rem] font-semibold text-primary tabular-nums">{{ fmtCompact(sum(selected.daily)) }}</dd>
                  <dt class="text-xs text-muted">30 days</dt>
                </div>
                <div class="flex flex-col items-end">
                  <dd class="text-[1.0625rem] font-semibold text-primary tabular-nums">1.9%</dd>
                  <dt class="text-xs text-muted">Unmatched</dt>
                </div>
              </dl>
            </template>
            <div class="pt-5">
              <HitsChart :values="selected.daily" />
            </div>
          </Panel>

          <Panel title="Redirect">
            <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-6 gap-y-3 text-sm">
              <dt class="text-muted select-none">Default</dt>
              <dd class="flex min-w-0 items-center gap-1">
                <span class="truncate font-mono text-primary">{{ selected.target }}</span>
                <CopyButton :value="selected.target" />
              </dd>
              <dt class="text-muted select-none">Status</dt>
              <dd class="text-primary">301 Moved permanently</dd>
              <dt class="text-muted select-none">Path</dt>
              <dd class="text-primary">Dropped</dd>
              <dt class="text-muted select-none">Query</dt>
              <dd class="text-primary">Dropped</dd>
              <dt class="text-muted select-none">Rules</dt>
              <dd class="text-primary tabular-nums">
                {{ ruleCounts.exact }} exact, {{ ruleCounts.prefix }} prefix, {{ ruleCounts.regex }} regex
              </dd>
            </dl>
          </Panel>

          <Panel
            title="Busiest rules"
            meta="30 days"
            flush
          >
            <ul>
              <li
                v-for="r in top"
                :key="r.id"
                class="flex h-11 items-center gap-3 border-t border-divider px-4.5 first:border-t-0"
              >
                <span class="w-14 shrink-0 text-xs text-muted select-none">{{ kindLabel[r.kind] }}</span>
                <span class="min-w-0 flex-1 truncate font-mono text-primary">{{ r.from }}</span>
                <TableMeter :value="r.hits30 / topMax" />
                <span class="w-14 text-right text-sm text-foreground tabular-nums">{{ fmt(r.hits30) }}</span>
              </li>
            </ul>
          </Panel>

          <Panel
            title="DNS and certificate"
            class="xl:col-span-2"
          >
            <dl class="grid gap-x-8 gap-y-3 text-sm sm:grid-cols-3">
              <div class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted select-none">A</dt>
                <dd class="flex items-center gap-1.5 font-mono text-primary">
                  <Icon
                    name="lucide:check"
                    class="shrink-0 text-status-up"
                  />{{ instance.ipv4 }}
                </dd>
              </div>
              <div class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted select-none">AAAA</dt>
                <dd class="flex min-w-0 items-center gap-1.5 font-mono text-primary">
                  <Icon
                    name="lucide:check"
                    class="shrink-0 text-status-up"
                  /><span class="truncate">{{ instance.ipv6 }}</span>
                </dd>
              </div>
              <div class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted select-none">Certificate</dt>
                <dd class="flex items-center gap-1.5 text-primary">
                  <Icon
                    name="lucide:check"
                    class="shrink-0 text-status-up"
                  />Valid until Feb 3, 2027
                </dd>
              </div>
            </dl>
          </Panel>
        </div>
      </section>
    </div>
  </AppShell>
</template>
