<script setup lang="ts">
import Sentence from '@/components/app/Sentence.vue'
import Icon from '@/components/Icon.vue'
import { EmptyState } from '@/components/ui/empty-state'
import type { Rule } from '@/generated'
import { ruleSentence } from '@/lib/rules'
import { useI18n } from '@/plugins/i18n'

/**
 * Rules as sentences, busiest first, with their visits. The rule the tester used is marked.
 * Editors open a rule by clicking it.
 */
const props = defineProps<{ rules: Rule[]; total: number; matched: string | null; canEdit: boolean }>()
const emit = defineEmits<{ open: [rule: Rule] }>()

const { t } = useI18n()
/** Long lists show their busiest rules first and the rest on request. */
const PAGE = 50
const showAll = ref(false)
const busiest = computed(() => props.rules.toSorted((a, b) => b.hits - a.hits))
const shown = computed(() => (showAll.value ? busiest.value : busiest.value.slice(0, PAGE)))
const temporary = (rule: Rule) => rule.status === 302 || rule.status === 307
</script>

<template>
  <EmptyState
    v-if="rules.length === 0"
    icon="lucide:signpost"
    :title="total === 0 ? t('rules.empty') : t('rules.noMatch')"
    :description="total === 0 ? t('rules.emptyBody') : undefined"
  />
  <div
    v-else
    class="overflow-hidden rounded-panel border border-hairline bg-card"
  >
    <ul
      class="divide-y divide-hairline"
      :aria-label="t('nav.rules')"
    >
      <li
        v-for="rule in shown"
        :key="rule.id"
        data-testid="rule-row"
        :data-matched="rule.id === matched || undefined"
      >
        <component
          :is="canEdit ? 'button' : 'div'"
          :type="canEdit ? 'button' : undefined"
          class="flex w-full items-start gap-6 px-5 py-5 text-left sm:px-7"
          :class="[
            rule.id === matched ? 'bg-accent-tint' : canEdit && 'transition-colors hover:bg-fill/50 motion-safe:duration-100',
            canEdit && 'cursor-pointer',
          ]"
          @click="canEdit && emit('open', rule)"
        >
          <span class="min-w-0 flex-1">
            <span
              v-if="rule.id === matched"
              class="mb-1 flex items-center gap-1.5 text-sm font-semibold text-accent-text select-none"
            >
              <Icon name="lucide:arrow-down-right" />
              {{ t('rules.tester.uses') }}
            </span>
            <Sentence
              tag="span"
              class="block text-muted"
              :class="!rule.enabled && 'line-through decoration-muted/60'"
              :segments="ruleSentence(rule)"
            />
            <span
              v-if="!rule.enabled || temporary(rule)"
              class="mt-1.5 flex gap-2 text-sm font-semibold text-muted select-none"
            >
              <span v-if="!rule.enabled">{{ t('rules.off') }}</span>
              <span v-if="temporary(rule)">{{ t('rules.temporary') }}</span>
            </span>
          </span>
          <span class="shrink-0 text-right whitespace-nowrap text-muted select-none">
            <span class="font-bold text-primary tabular-nums">{{ rule.hits.toLocaleString('en') }}</span>
            {{ t('rules.visits') }}
          </span>
        </component>
      </li>
    </ul>
    <div
      v-if="busiest.length > PAGE && !showAll"
      class="flex flex-wrap items-center justify-between gap-3 border-t border-hairline px-5 py-4 sm:px-7"
    >
      <span class="text-muted">{{ t('rules.busiest', { shown: PAGE, total: busiest.length }) }}</span>
      <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-2 font-semibold hover:underline"
        @click="showAll = true"
      >
        {{ t('rules.showAll') }}
        <Icon name="lucide:arrow-right" />
      </button>
    </div>
  </div>
</template>
