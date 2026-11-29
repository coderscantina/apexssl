<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import { audit, domains, fmt, me, perMinute, project, projectDomains, roleLabel } from '~/data/mock'
import { initials } from '~/lib/utils'

import Kbd from './Kbd.vue'
import LiveBars from './LiveBars.vue'
import Mark from './Mark.vue'
import ScopeButton from './ScopeButton.vue'

type Tab = 'Overview' | 'Domains' | 'Rules' | 'Stats' | 'Members' | 'Tokens' | 'Audit' | 'Settings'

/**
 * Round 2 frame: a thin top bar with the scope as a breadcrumb (instance, project, domain), a row
 * of underline tabs under it, and a status bar with live traffic, the latest change and the keys.
 * No sidebar and no inset canvas: hairlines separate the frame from the page.
 */
const props = withDefaults(
  defineProps<{
    tab: Tab
    /** Project id. Without it the scope is the whole instance. */
    project?: string
    domain?: string
    /** The rules editor brings its own status bar. */
    status?: boolean
  }>(),
  { project: undefined, domain: undefined, status: true }
)

const tabs: Tab[] = ['Overview', 'Domains', 'Rules', 'Stats', 'Members', 'Tokens', 'Audit', 'Settings']
const current = computed(() => (props.project ? project(props.project) : undefined))
const attention = computed(() => (props.project ? projectDomains(props.project) : domains).filter((d) => d.status !== 'active').length)
const rate = perMinute.at(-1) ?? 0
const latest = audit[0]
</script>

<template>
  <div class="flex h-svh flex-col bg-surface text-foreground">
    <header class="shrink-0 border-b border-hairline bg-sidebar select-none">
      <div class="flex h-14 items-center gap-1 px-3 sm:px-4">
        <RouterLink
          to="/"
          class="grid size-8 shrink-0 place-items-center rounded-md text-primary transition-colors hover:bg-fill"
          aria-label="ApexSSL"
        >
          <svg
            class="size-[19px]"
            viewBox="0 0 20 20"
            fill="none"
            stroke="currentColor"
            stroke-width="2.4"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="M3 14.5 10 3.5l7 11" />
            <path d="M2.5 18h15" />
          </svg>
        </RouterLink>
        <nav
          aria-label="Scope"
          class="flex min-w-0 items-center gap-0.5"
        >
          <span
            class="shrink-0 px-0.5 text-lg font-light text-faint"
            aria-hidden="true"
            >/</span
          >
          <ScopeButton
            v-if="current"
            :label="current.name"
            :meta="roleLabel[current.role]"
            class="max-sm:max-w-40"
          >
            <Mark :label="initials(current.name).slice(0, 1)" />
          </ScopeButton>
          <ScopeButton
            v-else
            label="All projects"
          >
            <Mark
              :label="initials(me.name)"
              round
            />
          </ScopeButton>
          <template v-if="domain">
            <span
              class="shrink-0 px-0.5 text-lg font-light text-faint"
              aria-hidden="true"
              >/</span
            >
            <ScopeButton
              :label="domain"
              class="max-sm:hidden"
            />
          </template>
        </nav>
        <div class="ml-auto flex items-center gap-2">
          <button
            type="button"
            class="flex h-8 w-64 cursor-pointer items-center gap-2 rounded-md border border-hairline bg-surface pr-1.5 pl-2.5 text-sm text-muted transition-colors hover:border-border-strong max-lg:w-52 max-md:hidden"
          >
            <Icon
              name="lucide:search"
              size="15"
              class="shrink-0"
            />
            <span class="min-w-0 flex-1 truncate text-left">Search or jump to</span>
            <Kbd>⌘K</Kbd>
          </button>
          <button
            type="button"
            class="grid size-8 cursor-pointer place-items-center rounded-md text-muted transition-colors hover:bg-fill hover:text-primary md:hidden"
            aria-label="Search or jump to"
          >
            <Icon name="lucide:search" />
          </button>
          <button
            type="button"
            class="grid size-8 shrink-0 cursor-pointer place-items-center rounded-full bg-fill-strong text-xs font-semibold text-primary transition-colors hover:bg-fill"
            :aria-label="`Account, ${me.name}`"
          >
            {{ initials(me.name) }}
          </button>
        </div>
      </div>
      <nav
        aria-label="Sections"
        class="flex h-11 items-stretch overflow-x-auto px-2 [scrollbar-width:none] sm:px-3"
      >
        <a
          v-for="t in tabs"
          :key="t"
          href="#"
          class="group relative flex shrink-0 items-center px-1 text-[0.875rem] transition-colors"
          :class="t === tab ? 'font-medium text-primary' : 'text-muted hover:text-primary'"
          :aria-current="t === tab ? 'page' : undefined"
        >
          <span class="flex h-8 items-center gap-1.5 rounded-md px-2 transition-colors group-hover:bg-fill">
            {{ t }}
            <span
              v-if="t === 'Domains' && attention"
              class="inline-grid h-[18px] min-w-[18px] place-items-center rounded-[5px] bg-status-pending/15 px-1 text-xs font-semibold text-warning tabular-nums dark:text-status-pending"
              :aria-label="`${attention} need attention`"
              >{{ attention }}</span
            >
          </span>
          <span
            v-if="t === tab"
            class="absolute inset-x-2 bottom-0 h-0.5 rounded-full bg-primary"
            aria-hidden="true"
          />
        </a>
      </nav>
    </header>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col">
      <slot />
    </div>

    <footer
      v-if="status"
      class="flex h-8 shrink-0 items-center gap-4 border-t border-hairline bg-sidebar px-4 text-xs text-muted select-none"
    >
      <span class="flex shrink-0 items-center gap-2">
        <LiveBars :values="perMinute" />
        <span class="tabular-nums"
          ><span class="font-semibold text-primary">{{ fmt(rate) }}</span> requests a minute</span
        >
      </span>
      <span
        v-if="latest"
        class="min-w-0 truncate max-md:hidden"
        >{{ latest.who }} {{ latest.what }} {{ latest.subject }}, {{ latest.when.toLowerCase() }}</span
      >
      <span class="ml-auto flex shrink-0 items-center gap-3 max-lg:hidden">
        <span class="flex items-center gap-1.5"><Kbd>⌘K</Kbd> Jump</span>
        <span class="flex items-center gap-1.5"><Kbd>/</Kbd> Filter</span>
        <span class="flex items-center gap-1.5"><Kbd>N</Kbd> Add domain</span>
      </span>
    </footer>
  </div>
</template>
