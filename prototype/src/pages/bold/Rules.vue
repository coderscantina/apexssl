<script setup lang="ts">
import BButton from '~/components/bold/BButton.vue'
import BoldFrame from '~/components/bold/BoldFrame.vue'
import Icon from '~/components/Icon.vue'
import { bare, fmt, ruleCounts, rules, rulesByHits, unmatched, type Rule } from '~/data/mock'
import type { IconName } from '~/lib/icons'

const matched = '/schlafexperte/wien'
const answer = 'schlafteq.com/de-ch/standorte/wien'

/** The busiest rules, with the one the tester matched kept in view. */
const shown = (() => {
  const top = rulesByHits.slice(0, 9)
  const hit = rules.find((r) => r.from === matched)
  return hit && !top.includes(hit) ? [...top, hit].sort((a, b) => b.hits30 - a.hits30) : top
})()

/** A rule as a sentence: the condition, the target, and what happens to the rest of the link. */
const sentence = (r: Rule) => {
  const to = bare(r.to).replace(/\*$/, '')
  if (r.kind === 'exact') return { when: 'When someone opens ', from: r.from, send: ', send them to ', to, rest: '' }
  if (r.kind === 'prefix')
    return { when: 'When a link starts with ', from: r.from.replace(/\*$/, ''), send: ', send it to ', to, rest: r.keepPath ? ' and keep the rest of the link' : '' }
  return { when: 'When a link matches the pattern ', from: r.from, send: ', send it to ', to, rest: '' }
}

const filters = [
  { label: 'All', count: rules.length },
  { label: 'Single links', count: ruleCounts.exact },
  { label: 'Whole sections', count: ruleCounts.prefix },
  { label: 'Patterns', count: ruleCounts.regex },
]

const view = ref<'sentences' | 'grid'>('sentences')
const views: { key: typeof view.value; label: string; icon: IconName }[] = [
  { key: 'sentences', label: 'Sentences', icon: 'lucide:text' },
  { key: 'grid', label: 'Grid', icon: 'lucide:table-2' },
]
</script>

<template>
  <BoldFrame
    active="rules"
    scope="Gesundheitshaus"
  >
    <main class="mx-auto w-full max-w-[1280px] flex-1 px-4 pt-6 pb-20 sm:px-8">
      <h1 class="text-[2.5rem] leading-[1.05] font-heading tracking-tight select-none sm:text-hero">schlafteq.ch</h1>
      <div class="mt-2 flex flex-wrap items-center gap-x-2 text-body text-b-muted">
        <p>
          <span class="select-none">Links without a rule go to </span><span class="font-mono text-b-ink">schlafteq.com/de-ch</span>
        </p>
        <BButton
          tone="ghost"
          class="h-10 px-3"
        >
          <Icon name="lucide:pencil" />
          Change
        </BButton>
      </div>

      <section class="mt-8 rounded-block bg-b-accent p-5 text-b-on-accent sm:p-8">
        <label
          for="try-link"
          class="block text-title font-bold select-none"
          >Try a link</label
        >
        <input
          id="try-link"
          value="schlafteq.ch/schlafexperte/wien?utm_source=google"
          class="mt-4 h-16 w-full rounded-field bg-b-canvas px-5 font-mono text-[1.125rem] text-b-ink outline-none focus:ring-4 focus:ring-b-on-accent/30 sm:h-[4.5rem] sm:px-6 sm:text-[1.375rem]"
        />
        <p class="mt-5 flex min-w-0 items-start gap-3 text-[1.375rem] leading-snug font-bold sm:text-[1.75rem]">
          <Icon
            name="lucide:arrow-right"
            class="mt-1 size-7 shrink-0 sm:mt-1.5"
          />
          <span class="min-w-0 [overflow-wrap:anywhere]"
            ><span class="select-none">Goes to </span><span class="font-mono font-semibold">{{ answer }}</span></span
          >
        </p>
        <p class="mt-2 text-body sm:pl-10">
          <span class="select-none">Permanently, by the rule for </span><span class="font-mono">{{ matched }}</span
          ><span class="select-none">. The ?utm_source part is left off.</span>
        </p>
      </section>

      <div class="mt-10 flex flex-wrap items-center gap-3 select-none">
        <div class="relative min-w-0 flex-1 basis-64">
          <Icon
            name="lucide:search"
            size="20"
            class="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-b-muted"
          />
          <input
            placeholder="Find a rule"
            aria-label="Find a rule"
            class="h-12 w-full rounded-field border-2 border-b-line bg-b-canvas pr-4 pl-12 text-body text-b-ink outline-none placeholder:text-b-muted focus:border-b-accent"
          />
        </div>
        <div
          class="flex flex-wrap gap-1 rounded-field bg-b-card p-1 max-md:w-full"
          role="radiogroup"
          aria-label="Rule type"
        >
          <button
            v-for="(f, i) in filters"
            :key="f.label"
            type="button"
            role="radio"
            :aria-checked="i === 0"
            class="flex h-10 shrink-0 cursor-pointer items-center gap-2 rounded-[9px] px-3.5 text-body font-semibold transition-colors"
            :class="i === 0 ? 'bg-b-raised text-b-ink' : 'text-b-muted hover:text-b-ink'"
          >
            {{ f.label }}
            <span class="font-normal text-b-muted tabular-nums">{{ fmt(f.count) }}</span>
          </button>
        </div>
        <div
          class="flex gap-1 rounded-field bg-b-card p-1"
          role="radiogroup"
          aria-label="View"
        >
          <button
            v-for="v in views"
            :key="v.key"
            type="button"
            role="radio"
            :aria-checked="view === v.key"
            :aria-label="v.label"
            :title="v.label"
            class="grid size-10 cursor-pointer place-items-center rounded-[9px] transition-colors"
            :class="view === v.key ? 'bg-b-raised text-b-ink' : 'text-b-muted hover:text-b-ink'"
            @click="view = v.key"
          >
            <Icon
              :name="v.icon"
              size="20"
            />
          </button>
        </div>
        <BButton tone="accent">
          <Icon name="lucide:plus" />
          Add a rule
        </BButton>
      </div>

      <div class="mt-5 grid grid-cols-1 items-start gap-5 xl:grid-cols-[minmax(0,1fr)_380px]">
        <div class="overflow-hidden rounded-block bg-b-card">
          <template v-if="view === 'sentences'">
            <div
              v-for="r in shown"
              :key="r.id"
              class="flex flex-wrap items-baseline gap-x-6 gap-y-1 border-t border-b-line px-5 py-5 first:border-t-0 sm:px-7"
              :class="r.from === matched && 'bg-b-accent-tint'"
            >
              <p class="min-w-0 flex-1 basis-80 text-body leading-relaxed">
                <span
                  v-if="r.from === matched"
                  class="mb-1 flex items-center gap-1.5 text-sm font-semibold text-b-accent-ink select-none"
                >
                  <Icon
                    name="lucide:arrow-down-right"
                    size="16"
                  />
                  Your test link uses this rule
                </span>
                <span class="text-b-muted select-none">{{ sentence(r).when }}</span>
                <span class="font-mono font-medium max-md:[overflow-wrap:anywhere] md:whitespace-nowrap">{{ sentence(r).from }}</span>
                <span class="text-b-muted select-none">{{ sentence(r).send }}</span>
                <span class="font-mono font-medium max-md:[overflow-wrap:anywhere] md:whitespace-nowrap">{{ sentence(r).to }}</span>
                <span
                  v-if="sentence(r).rest"
                  class="text-b-muted select-none"
                  >{{ sentence(r).rest }}</span
                >
              </p>
              <p class="shrink-0 text-body text-b-muted select-none">
                <span class="font-bold text-b-ink tabular-nums">{{ fmt(r.hits30) }}</span> visits
              </p>
            </div>
          </template>
          <table
            v-else
            class="w-full text-left text-sm"
          >
            <thead class="text-b-muted select-none">
              <tr>
                <th class="px-5 py-3 font-normal">From</th>
                <th class="px-5 py-3 font-normal">To</th>
                <th class="px-5 py-3 text-right font-normal">Code</th>
                <th class="px-5 py-3 text-right font-normal">30 days</th>
              </tr>
            </thead>
            <tbody>
              <tr
                v-for="r in shown"
                :key="r.id"
                class="border-t border-b-line"
              >
                <td class="px-5 py-2 font-mono">{{ r.from }}</td>
                <td class="px-5 py-2 font-mono">{{ bare(r.to) }}</td>
                <td class="px-5 py-2 text-right tabular-nums">{{ r.code }}</td>
                <td class="px-5 py-2 text-right tabular-nums">{{ fmt(r.hits30) }}</td>
              </tr>
            </tbody>
          </table>
          <div class="flex flex-wrap items-center justify-between gap-3 border-t border-b-line px-5 py-4 select-none sm:px-7">
            <p class="text-body text-b-muted">The {{ shown.length }} busiest of {{ fmt(rules.length) }} rules</p>
            <BButton tone="ghost">
              Show all
              <Icon name="lucide:arrow-right" />
            </BButton>
          </div>
        </div>

        <aside class="rounded-block bg-b-card p-5 sm:p-7">
          <h2 class="text-title font-bold select-none">Links with no rule</h2>
          <p class="mt-1.5 text-body text-b-muted select-none">Opened this week and sent to the default.</p>
          <ul class="mt-4">
            <li
              v-for="u in unmatched.slice(0, 6)"
              :key="u.path"
              class="flex items-center gap-3 border-t border-b-line py-3"
            >
              <div class="min-w-0 flex-1">
                <p class="truncate font-mono">{{ u.path }}</p>
                <p class="text-sm text-b-muted select-none">
                  <span class="tabular-nums">{{ fmt(u.hits) }}</span> visits
                </p>
              </div>
              <button
                type="button"
                class="flex h-10 shrink-0 cursor-pointer items-center gap-1.5 rounded-field bg-b-raised px-3.5 font-semibold transition-colors select-none hover:bg-b-line"
              >
                <Icon
                  name="lucide:plus"
                  size="16"
                />
                Rule
              </button>
            </li>
          </ul>
        </aside>
      </div>
    </main>
  </BoldFrame>
</template>
