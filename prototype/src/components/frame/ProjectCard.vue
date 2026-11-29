<script setup lang="ts">
import Sparkline from '~/components/domain/Sparkline.vue'
import Icon from '~/components/Icon.vue'
import { fmt, lastChange, projectDaily, projectDomains, roleLabel, type Project } from '~/data/mock'
import { initials } from '~/lib/utils'

import Mark from './Mark.vue'

/** A project on the overview grid: name and role, today's hits over 30 days, and what needs the user. */
const props = defineProps<{ project: Project }>()

const list = computed(() => projectDomains(props.project.id))
const daily = computed(() => projectDaily(props.project.id))
const pending = computed(() => list.value.filter((d) => d.status === 'pending-dns').length)
const invalid = computed(() => list.value.filter((d) => d.status === 'invalid').length)
</script>

<template>
  <article class="flex min-w-0 cursor-pointer flex-col rounded-panel border border-hairline bg-card p-4 transition-colors hover:border-border-strong">
    <div class="flex min-w-0 items-center gap-2.5">
      <Mark
        :label="initials(project.name).slice(0, 1)"
        :size="28"
      />
      <div class="min-w-0 flex-1">
        <h3 class="truncate text-sm font-semibold text-primary">{{ project.name }}</h3>
        <p class="truncate text-xs text-muted">{{ list.length }} {{ list.length === 1 ? 'domain' : 'domains' }} · {{ roleLabel[project.role] }}</p>
      </div>
      <Icon
        v-if="!pending && !invalid"
        name="lucide:check"
        size="16"
        class="shrink-0 text-muted"
        aria-label="All active"
      />
    </div>
    <div class="mt-4 flex items-end justify-between gap-3">
      <p class="leading-none">
        <span class="block text-xl font-semibold text-primary tabular-nums">{{ fmt(daily.at(-1) ?? 0) }}</span>
        <span class="mt-1.5 block text-xs text-muted">today</span>
      </p>
      <Sparkline
        :values="daily"
        :width="104"
        :height="34"
        :area="5"
      />
    </div>
    <p
      v-if="pending || invalid"
      class="mt-3 flex items-center gap-2 border-t border-divider pt-3 text-xs font-medium text-primary"
    >
      <span
        class="size-2 shrink-0 rounded-full"
        :class="invalid ? 'bg-destructive' : 'bg-status-pending'"
        aria-hidden="true"
      />
      <span class="truncate">{{ invalid ? `${invalid} invalid configuration` : `${pending} pending DNS` }}</span>
    </p>
    <p
      v-else
      class="mt-3 truncate border-t border-divider pt-3 text-xs text-muted"
    >
      {{ lastChange[project.id] }}
    </p>
  </article>
</template>
