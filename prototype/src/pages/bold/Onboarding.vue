<script setup lang="ts">
import BButton from '~/components/bold/BButton.vue'
import BCopy from '~/components/bold/BCopy.vue'
import BoldFrame from '~/components/bold/BoldFrame.vue'
import Icon from '~/components/Icon.vue'
import { onboardingRecords } from '~/data/mock'

/** Records still to do lead, each as one big block; the ones already in fold to a line at the end. */
const todo = onboardingRecords.filter((r) => r.state !== 'found')
const done = onboardingRecords.filter((r) => r.state === 'found')

const heading = { waiting: 'Add this record', wrong: 'Change this record' } as const
const steps = [
  { label: 'Add the domain', state: 'done' },
  { label: 'Point DNS here', state: 'now' },
  { label: 'Get the certificate', state: 'next' },
] as const
</script>

<template>
  <BoldFrame
    active="domains"
    scope="Gesundheitshaus"
  >
    <main class="mx-auto w-full max-w-[1040px] flex-1 px-4 pt-4 pb-20 sm:px-8">
      <a
        href="#"
        class="-ml-3 inline-flex h-11 items-center gap-2 rounded-field px-3 text-body font-semibold text-b-muted transition-colors select-none hover:bg-b-card hover:text-b-ink"
        @click.prevent
      >
        <Icon
          name="lucide:arrow-left"
          size="20"
        />
        Domains
      </a>

      <ol
        class="mt-6 grid grid-cols-3 gap-2 select-none"
        aria-label="Progress"
      >
        <li
          v-for="s in steps"
          :key="s.label"
          :aria-current="s.state === 'now' ? 'step' : undefined"
        >
          <span
            class="block h-2 rounded-full"
            :class="s.state === 'next' ? 'bg-b-raised' : 'bg-b-accent'"
          />
          <span
            class="mt-2 flex items-center gap-1.5 text-sm max-sm:text-[0.8125rem]"
            :class="s.state === 'now' ? 'font-bold text-b-ink' : 'text-b-muted'"
          >
            <Icon
              v-if="s.state === 'done'"
              name="lucide:check"
              size="16"
              class="max-sm:hidden"
            />
            {{ s.label }}
          </span>
        </li>
      </ol>

      <h1 class="mt-12 text-[2.5rem] leading-[1.05] font-heading tracking-tight select-none sm:text-hero">Point schlafteq.de here</h1>
      <p class="mt-4 max-w-[680px] text-body text-b-muted select-none">
        Make these changes where the DNS for schlafteq.de is managed, usually at the company you bought it from. We check on our own and get the
        certificate as soon as they are right.
      </p>

      <div class="mt-10 flex flex-wrap items-center gap-x-5 gap-y-3 rounded-block bg-b-card px-7 py-5 select-none">
        <span class="relative grid size-4 shrink-0 place-items-center">
          <span class="absolute size-4 rounded-full bg-b-accent-ink/40 motion-safe:animate-ping" />
          <span class="size-3 rounded-full bg-b-accent-ink" />
        </span>
        <p class="min-w-0 flex-1 basis-60 text-title font-bold">Waiting for 2 of 3 records</p>
        <p class="text-body text-b-muted tabular-nums">Checked 14:02:31</p>
        <BButton>
          <Icon name="lucide:refresh-cw" />
          Check now
        </BButton>
      </div>

      <section
        v-for="r in todo"
        :key="r.type + r.name"
        class="mt-5 rounded-block p-5 sm:p-7"
        :class="r.state === 'wrong' ? 'bg-b-problem-tint ring-2 ring-b-problem/60 ring-inset' : 'bg-b-card'"
      >
        <div class="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1 select-none">
          <h2 class="text-[1.75rem] leading-tight font-heading tracking-tight">{{ heading[r.state as keyof typeof heading] }}</h2>
          <p
            class="flex items-center gap-2 text-body font-semibold"
            :class="r.state === 'wrong' ? 'text-b-problem-ink' : 'text-b-accent-ink'"
          >
            <Icon
              :name="r.state === 'wrong' ? 'lucide:triangle-alert' : 'lucide:hourglass'"
              size="18"
            />
            {{ r.state === 'wrong' ? 'Points somewhere else' : 'Not found yet' }}
          </p>
        </div>
        <p
          v-if="r.seen"
          class="mt-2 text-body"
        >
          <span class="select-none">Right now it points to </span><span class="font-mono">{{ r.seen }}</span><span class="select-none">. Replace that value.</span>
        </p>
        <p
          v-else-if="r.type === 'AAAA'"
          class="mt-2 text-body text-b-muted select-none"
        >
          Remove any other AAAA record on <span class="font-mono text-b-ink select-text">@</span>.
        </p>

        <dl class="mt-6 grid grid-cols-2 gap-3 sm:grid-cols-[140px_140px_minmax(0,1fr)]">
          <div>
            <dt class="text-sm text-b-muted select-none">Type</dt>
            <dd class="mt-1.5 flex h-16 items-center rounded-field bg-b-canvas px-5 text-[1.375rem] font-bold">{{ r.type }}</dd>
          </div>
          <div>
            <dt class="text-sm text-b-muted select-none">Name</dt>
            <dd class="mt-1.5 flex h-16 items-center rounded-field bg-b-canvas px-5 font-mono text-[1.375rem]">{{ r.name }}</dd>
          </div>
          <div class="col-span-2 min-w-0 sm:col-span-1">
            <dt class="text-sm text-b-muted select-none">Value</dt>
            <dd class="mt-1.5 flex min-h-16 min-w-0 items-center gap-3 rounded-field bg-b-canvas py-2 pr-2 pl-5">
              <span class="min-w-0 flex-1 font-mono text-[1.125rem] [overflow-wrap:anywhere] sm:text-[1.375rem]">{{ r.value }}</span>
              <BCopy
                :value="r.value"
                tone="accent"
              />
            </dd>
          </div>
        </dl>
      </section>

      <div
        v-for="r in done"
        :key="r.type + r.name"
        class="mt-5 flex flex-wrap items-center gap-x-4 gap-y-1 rounded-block bg-b-card px-7 py-5"
      >
        <span class="grid size-9 shrink-0 place-items-center rounded-full bg-b-accent text-b-on-accent">
          <Icon
            name="lucide:check"
            size="20"
          />
        </span>
        <p class="text-body font-semibold select-none">
          {{ r.type }} record on <span class="font-mono font-normal select-text">{{ r.name }}</span> is in
        </p>
        <p class="font-mono text-b-muted">{{ r.value }}</p>
      </div>

      <div class="mt-12 flex flex-wrap items-center justify-between gap-4 border-t border-b-line pt-8 select-none">
        <p class="text-body text-b-muted">Someone else looks after your DNS? Send them these steps.</p>
        <BButton>
          <Icon name="lucide:send" />
          Copy as a message
        </BButton>
      </div>
    </main>
  </BoldFrame>
</template>
