<script setup lang="ts">
import CopyButton from '~/components/CopyButton.vue'
import Icon from '~/components/Icon.vue'
import { Input } from '~/components/ui/input'

/**
 * Test a URL against the domain's rules: the Location it gets, the rule that matched, and the
 * precedence trail (exact, longest prefix, regex in order, default) so a surprise explains itself.
 * `layout` stacks it in a side panel or lays it out as one wide bar.
 */
defineProps<{ layout?: 'stack' | 'bar' }>()

const location = 'https://schlafteq.com/de-ch/standorte/wien'
const trail = [
  { step: 'Exact path', result: '/schlafexperte/wien', state: 'match' },
  { step: 'Longest prefix', result: '/schlafexperte/* matches too, exact wins', state: 'skipped' },
  { step: 'Regex in order', result: 'Not reached', state: 'skipped' },
  { step: 'Default', result: 'Not used', state: 'skipped' },
] as const
</script>

<template>
  <div
    v-if="layout === 'bar'"
    class="flex flex-col gap-3"
  >
    <div class="flex flex-wrap items-center gap-3">
      <div class="relative min-w-64 flex-1">
        <Icon
          name="lucide:flask-conical"
          class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-muted"
        />
        <Input
          model-value="schlafteq.ch/schlafexperte/wien?utm_source=google"
          class="h-10 pl-9 font-mono text-sm"
          aria-label="URL to test"
        />
      </div>
      <Icon
        name="lucide:arrow-right"
        class="shrink-0 text-muted max-md:hidden"
      />
      <div class="flex min-w-64 flex-1 items-center gap-2.5 rounded-md bg-fill py-1.5 pr-1 pl-3">
        <span class="shrink-0 text-sm font-semibold text-primary tabular-nums">301</span>
        <span class="min-w-0 flex-1 truncate font-mono text-primary">{{ location }}</span>
        <CopyButton :value="location" />
      </div>
    </div>
    <p class="text-sm text-muted select-none">
      Matched the exact path <span class="font-mono text-primary">/schlafexperte/wien</span>. The prefix
      <span class="font-mono">/schlafexperte/*</span> also matches, exact wins. Query dropped, this rule does not keep it.
    </p>
  </div>

  <div
    v-else
    class="flex flex-col gap-4"
  >
    <Input
      model-value="schlafteq.ch/schlafexperte/wien?utm_source=google"
      class="h-10 font-mono text-sm"
      aria-label="URL to test"
    />
    <div class="rounded-control bg-fill p-3.5">
      <p class="text-xs text-muted select-none">Location</p>
      <div class="mt-0.5 flex min-w-0 items-start gap-1">
        <p class="min-w-0 flex-1 font-mono text-primary">
          <template
            v-for="(part, i) in location.split('/')"
            :key="i"
            ><template v-if="i > 0">/<wbr /></template>{{ part }}</template
          >
        </p>
        <CopyButton
          :value="location"
          class="-mt-1"
        />
      </div>
      <p class="mt-2 text-sm text-foreground select-none">
        <span class="font-semibold text-primary tabular-nums">301</span> · query dropped
      </p>
    </div>
    <ol class="flex flex-col">
      <li
        v-for="t in trail"
        :key="t.step"
        class="flex gap-3 border-t border-divider py-2.5 first:border-0"
      >
        <Icon
          :name="t.state === 'match' ? 'lucide:circle-check' : 'lucide:circle-minus'"
          class="mt-0.5 shrink-0"
          :class="t.state === 'match' ? 'text-accent-text' : 'text-faint'"
        />
        <div class="min-w-0">
          <p
            class="text-sm select-none"
            :class="t.state === 'match' ? 'font-medium text-primary' : 'text-foreground'"
          >
            {{ t.step }}
          </p>
          <p
            class="text-sm"
            :class="t.state === 'match' ? 'font-mono text-primary' : 'text-muted'"
          >
            {{ t.result }}
          </p>
        </div>
      </li>
    </ol>
  </div>
</template>
