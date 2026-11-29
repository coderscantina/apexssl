<script setup lang="ts">
import { EmptyState } from '@/components/ui/empty-state'
import type { Rule } from '@/generated'
import { prefixBase } from '@/lib/rules'
import { cn } from '@/lib/utils'
import { useI18n } from '@/plugins/i18n'

/**
 * The busiest rules of the range, each a button that shows its own days in the chart. The bar
 * under each rule is its share of the busiest one.
 */
const props = defineProps<{ rules: Rule[] | undefined; picked: Rule | null; dense?: boolean }>()
const emit = defineEmits<{ pick: [rule: Rule] }>()
const { t } = useI18n()

const top = computed(() => Math.max(1, ...(props.rules ?? []).map((rule) => rule.hits)))
const source = (rule: Rule) => (rule.kind === 'prefix' ? prefixBase(rule.source) : rule.source)
const target = (rule: Rule) => rule.target.replace(/^https?:\/\//, '')
</script>

<template>
  <EmptyState
    v-if="rules && rules.length === 0"
    class="border-0 py-8"
    icon="lucide:signpost"
    :title="t('stats.busiestEmpty')"
  />
  <ul
    v-else
    class="divide-y divide-hairline"
    :aria-label="t('stats.busiest')"
  >
    <li
      v-for="rule in rules"
      :key="rule.id"
    >
      <button
        type="button"
        :aria-pressed="picked?.id === rule.id"
        :class="
          cn(
            'flex w-full cursor-pointer items-center gap-5 text-left transition-colors motion-safe:duration-100',
            dense ? 'px-4.5 py-3' : 'px-4.5 py-4',
            picked?.id === rule.id ? 'bg-accent-tint' : 'hover:bg-fill/50'
          )
        "
        @click="emit('pick', rule)"
      >
        <span class="min-w-0 flex-1">
          <span class="block truncate font-mono">{{ source(rule) }}</span>
          <span
            v-if="!dense"
            class="mt-0.5 block truncate text-sm text-muted"
          >
            {{ target(rule) }}
          </span>
          <span
            class="mt-2 block h-1 rounded-full bg-accent"
            :style="{ width: `${(rule.hits / top) * 100}%` }"
            aria-hidden="true"
          />
        </span>
        <span class="shrink-0 font-bold tabular-nums">{{ rule.hits.toLocaleString('en') }}</span>
      </button>
    </li>
  </ul>
</template>
