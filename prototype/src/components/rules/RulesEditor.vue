<script setup lang="ts">
/** The settled rules editor: toolbar, dense grid with a status bar, unmatched paths beside it. */
import RuleKind from '~/components/rules/RuleKind.vue'
import RulesToolbar from '~/components/rules/RulesToolbar.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableMeter, TableRow } from '~/components/ui/table'
import { fmt, onHost, rules, rulesByHits, unmatched } from '~/data/mock'

const rows = rulesByHits.slice(0, 26)
const max = rows[0]?.hits30 ?? 1
const selected = { row: 4, col: 'to' }
const changed = new Set([2, 7])
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <div class="flex min-h-14 shrink-0 flex-wrap items-center gap-3 border-b border-hairline px-5 py-2.5">
      <RulesToolbar />
      <div class="ml-auto flex items-center gap-2 select-none">
        <span class="text-sm text-muted">2 unsaved changes</span>
        <Button variant="ghost">Discard</Button>
        <Button variant="accent">Save</Button>
      </div>
    </div>
    <div class="flex min-h-0 flex-1 max-lg:flex-col max-lg:overflow-y-auto">
      <main class="flex min-h-0 min-w-0 flex-1 flex-col max-lg:h-[70svh] max-lg:flex-none">
        <div class="min-h-0 flex-1 overflow-auto [--table-head:34px] [--table-row:32px]">
          <Table
            bare
            label="Rules"
            class="table-fixed border-b border-divider max-lg:min-w-[880px]"
          >
            <TableHeader class="sticky top-0 z-10">
              <TableRow>
                <TableHead class="w-10 px-0 text-center">#</TableHead>
                <TableHead class="w-[76px] px-2.5">Type</TableHead>
                <TableHead class="w-[25%] border-l border-divider px-3">From</TableHead>
                <TableHead class="border-l border-divider px-3">To <span class="font-normal">schlafteq.com</span></TableHead>
                <TableHead
                  numeric
                  class="w-[60px] border-l border-divider px-3"
                  >Code</TableHead
                >
                <TableHead class="w-14 border-l border-divider px-0 text-center">Path</TableHead>
                <TableHead class="w-16 border-l border-divider px-0 text-center">Query</TableHead>
                <TableHead
                  numeric
                  class="w-36 border-l border-divider px-3"
                  >Hits, 30 d</TableHead
                >
              </TableRow>
            </TableHeader>
            <TableBody>
              <TableRow
                v-for="(r, i) in rows"
                :key="r.id"
                :data-state="i === selected.row ? 'selected' : undefined"
              >
                <TableCell class="px-0 py-0 text-center text-xs text-muted tabular-nums">{{ i + 1 }}</TableCell>
                <TableCell class="px-2.5 py-0"><RuleKind :kind="r.kind" /></TableCell>
                <TableCell
                  kind="subject"
                  class="relative truncate px-3 py-0 font-mono font-normal"
                >
                  <span
                    v-if="changed.has(i)"
                    class="absolute top-1 right-1 size-1.5 rounded-full bg-accent-text"
                    aria-label="Changed"
                  />{{ r.from }}</TableCell
                >
                <TableCell
                  kind="secondary"
                  class="truncate px-3 py-0 font-mono"
                  :class="i === selected.row && 'text-primary outline-2 -outline-offset-2 outline-ring'"
                  :title="r.to"
                  >{{ onHost(r.to, 'schlafteq.com') }}</TableCell
                >
                <TableCell
                  kind="numeric"
                  class="px-3 py-0"
                  >{{ r.code }}</TableCell
                >
                <TableCell class="px-0 py-0 text-center">
                  <Icon
                    v-if="r.keepPath"
                    name="lucide:check"
                    class="inline text-foreground"
                  />
                  <span
                    v-else
                    class="text-faint"
                    >–</span
                  >
                </TableCell>
                <TableCell class="px-0 py-0 text-center">
                  <Icon
                    v-if="r.keepQuery"
                    name="lucide:check"
                    class="inline text-foreground"
                  />
                  <span
                    v-else
                    class="text-faint"
                    >–</span
                  >
                </TableCell>
                <TableCell
                  kind="key"
                  class="px-3 py-0"
                >
                  <span class="flex items-center justify-end gap-2.5">
                    <TableMeter :value="r.hits30 / max" />
                    <span class="w-11">{{ fmt(r.hits30) }}</span>
                  </span>
                </TableCell>
              </TableRow>
            </TableBody>
          </Table>
        </div>
        <div class="flex h-9 shrink-0 items-center gap-4 border-t border-hairline px-5 text-xs text-muted select-none">
          <span class="tabular-nums">{{ fmt(rules.length) }} rules</span>
          <span>Row 5, To</span>
          <span class="ml-auto max-md:hidden">Enter edits · Tab moves · ⌘S saves</span>
        </div>
      </main>
      <aside
        aria-label="Unmatched paths"
        class="flex shrink-0 flex-col border-hairline bg-card lg:w-[320px] lg:border-l"
      >
        <div class="flex h-14 shrink-0 items-center gap-2 px-4.5 select-none">
          <h2 class="text-[1.0625rem] font-semibold text-primary">Unmatched</h2>
          <span class="text-sm text-muted">· today</span>
          <span class="ml-auto text-sm text-muted tabular-nums">1.9% of hits</span>
        </div>
        <ul class="min-h-0 flex-1 lg:overflow-y-auto">
          <li
            v-for="u in unmatched"
            :key="u.path"
            class="flex items-center gap-3 border-t border-divider py-2 pr-2.5 pl-4.5"
          >
            <div class="min-w-0 flex-1">
              <p class="truncate font-mono text-primary">{{ u.path }}</p>
              <p class="text-xs text-muted tabular-nums select-none">{{ fmt(u.hits) }} hits · last {{ u.lastSeen }}</p>
            </div>
            <Button
              variant="fill"
              size="sm"
            >
              <Icon name="lucide:plus" />
              Rule
            </Button>
          </li>
        </ul>
        <p class="border-t border-divider px-4.5 py-3 text-sm text-muted select-none">Unmatched paths go to the default target, https://schlafteq.com/de-ch.</p>
      </aside>
    </div>
  </div>
</template>
