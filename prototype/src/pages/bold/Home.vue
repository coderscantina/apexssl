<script setup lang="ts">
import BButton from '~/components/bold/BButton.vue'
import BoldFrame from '~/components/bold/BoldFrame.vue'
import Icon from '~/components/Icon.vue'
import { bare, domains, fmt, plainStatus, project, sum, today, type Domain } from '~/data/mock'

const total = sum(domains.map(today))
const peak = (d: Domain) => Math.max(1, ...d.daily)

/** Problems first, then the domains still being set up, then the rest by today's visits. */
const weight = { invalid: 0, 'pending-dns': 1, issuing: 2, active: 3 } as const
const list = [...domains].sort((a, b) => weight[a.status] - weight[b.status] || today(b) - today(a))
</script>

<template>
  <BoldFrame active="home">
    <main class="mx-auto w-full max-w-[1280px] flex-1 px-4 pt-6 pb-20 sm:px-8">
      <h1 class="text-[2.5rem] leading-[1.05] font-heading tracking-tight select-none sm:text-hero">Two things need you</h1>

      <div class="mt-8 grid gap-5 lg:grid-cols-3">
        <section class="flex min-h-[260px] flex-col rounded-block bg-b-accent p-7 text-b-on-accent">
          <p class="flex items-center gap-2 text-body font-semibold select-none">
            <Icon
              name="lucide:hourglass"
              size="20"
            />
            Setting up
          </p>
          <h2 class="mt-3 text-[1.875rem] leading-[1.1] font-heading tracking-tight select-none">Finish schlafteq.de: two DNS records left</h2>
          <p class="mt-3 text-body">The A record is in. AAAA and www still need a change.</p>
          <BButton
            tone="on-accent"
            class="mt-auto self-start"
          >
            Show the records
            <Icon name="lucide:arrow-right" />
          </BButton>
        </section>

        <section class="flex min-h-[260px] flex-col rounded-block bg-b-problem p-7 text-b-on-problem">
          <p class="flex items-center gap-2 text-body font-semibold select-none">
            <Icon
              name="lucide:triangle-alert"
              size="20"
            />
            Not reachable since Nov 25
          </p>
          <h2 class="mt-3 text-[1.875rem] leading-[1.1] font-heading tracking-tight select-none">rockhouse.at points to the wrong server</h2>
          <p class="mt-3 text-body">Its A record now says <span class="font-mono">185.53.177.20</span>.</p>
          <BButton
            tone="on-problem"
            class="mt-auto self-start"
          >
            Show how to fix it
            <Icon name="lucide:arrow-right" />
          </BButton>
        </section>

        <form
          class="flex min-h-[260px] flex-col rounded-block bg-b-card p-7"
          @submit.prevent
        >
          <p class="flex items-center gap-2 text-body font-semibold text-b-muted select-none">
            <Icon
              name="lucide:plus"
              size="20"
            />
            New
          </p>
          <h2 class="mt-3 text-[1.875rem] leading-[1.1] font-heading tracking-tight select-none">Add a domain</h2>
          <label
            for="new-domain"
            class="mt-3 text-body text-b-muted select-none"
            >Send its visitors anywhere you like.</label
          >
          <div class="mt-auto flex gap-2 pt-5">
            <input
              id="new-domain"
              placeholder="example.com"
              class="h-12 min-w-0 flex-1 rounded-field border-2 border-b-line bg-b-canvas px-4 text-body text-b-ink outline-none placeholder:text-b-muted focus:border-b-accent"
            />
            <BButton tone="accent">Add</BButton>
          </div>
        </form>
      </div>

      <div class="mt-16 flex flex-wrap items-end justify-between gap-x-6 gap-y-2 select-none">
        <h2 class="text-[2rem] leading-none font-heading tracking-tight">Your domains</h2>
        <p class="text-body text-b-muted">
          <span class="text-title font-bold text-b-ink tabular-nums">{{ fmt(total) }}</span> visits today
        </p>
      </div>

      <div class="mt-5 overflow-hidden rounded-block bg-b-card">
        <div
          class="grid grid-cols-[minmax(0,1.2fr)_minmax(0,1.2fr)_minmax(0,1.2fr)_150px_90px] gap-6 px-7 pt-5 pb-3 text-sm text-b-muted select-none max-lg:hidden"
        >
          <span>Domain</span>
          <span>Status</span>
          <span>Sends visitors to</span>
          <span>Last 30 days</span>
          <span class="text-right">Today</span>
        </div>
        <a
          v-for="d in list"
          :key="d.name"
          href="#"
          class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-6 gap-y-1 border-t border-b-line px-5 py-4 transition-colors first-of-type:border-t-0 hover:bg-b-raised sm:px-7 lg:grid-cols-[minmax(0,1.2fr)_minmax(0,1.2fr)_minmax(0,1.2fr)_150px_90px] lg:py-5 lg:first-of-type:border-t"
          @click.prevent
        >
          <span class="min-w-0">
            <span class="block truncate text-[1.375rem] leading-tight font-semibold">{{ d.name }}</span>
            <span class="block truncate text-sm text-b-muted select-none">{{ project(d.project).name }}</span>
          </span>
          <span
            class="flex items-center gap-2 text-body select-none max-lg:col-start-1 max-lg:row-start-2"
            :class="{
              'text-b-muted': d.status === 'active',
              'font-semibold text-b-accent-ink': d.status === 'pending-dns' || d.status === 'issuing',
              'font-semibold text-b-problem-ink': d.status === 'invalid',
            }"
          >
            <Icon
              :name="d.status === 'active' ? 'lucide:check' : d.status === 'invalid' ? 'lucide:triangle-alert' : 'lucide:hourglass'"
              size="18"
              class="shrink-0"
            />
            {{ plainStatus[d.status] }}
          </span>
          <span class="min-w-0 truncate font-mono text-b-ink max-lg:hidden">{{ bare(d.target) }}</span>
          <svg
            class="h-9 w-full max-lg:hidden"
            viewBox="0 0 150 36"
            preserveAspectRatio="none"
            aria-hidden="true"
          >
            <rect
              v-for="(v, i) in d.daily"
              :key="i"
              :x="i * 5"
              :y="36 - Math.max(v > 0 ? 2 : 1, (v / peak(d)) * 36)"
              width="3.5"
              :height="Math.max(v > 0 ? 2 : 1, (v / peak(d)) * 36)"
              rx="1"
              :class="i === 29 ? 'fill-b-accent-ink' : 'fill-b-muted/45'"
            />
          </svg>
          <span
            class="text-right text-title font-bold tabular-nums max-lg:col-start-2 max-lg:row-span-2 max-lg:row-start-1"
            :class="today(d) === 0 && 'text-b-muted'"
            >{{ today(d) === 0 ? '0' : fmt(today(d)) }}</span
          >
        </a>
      </div>
    </main>
  </BoldFrame>
</template>
