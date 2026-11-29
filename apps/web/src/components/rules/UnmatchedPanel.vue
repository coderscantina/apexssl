<script setup lang="ts">
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import type { UnmatchedPath } from '@/composables/useDomainStats'
import { useI18n } from '@/plugins/i18n'

/** Links that got the default in the last 30 days, each one click from a rule of its own. */
defineProps<{ paths: UnmatchedPath[]; canEdit: boolean }>()
const emit = defineEmits<{ rule: [path: string] }>()

const { t } = useI18n()
</script>

<template>
  <section
    class="rounded-panel border border-hairline bg-card p-5 sm:p-7"
    aria-labelledby="unmatched-title"
  >
    <h2
      id="unmatched-title"
      class="text-title"
    >
      {{ t('rules.unmatched.title') }}
    </h2>
    <p class="mt-1 text-muted">{{ t('rules.unmatched.lead') }}</p>
    <ul class="mt-4 divide-y divide-hairline border-t border-hairline">
      <li
        v-for="item in paths"
        :key="item.path"
        class="flex items-center gap-3 py-3"
      >
        <span class="min-w-0 flex-1">
          <span class="block truncate font-mono text-sm">{{ item.path }}</span>
          <span class="text-sm text-muted tabular-nums">
            {{ item.hits.toLocaleString('en') }} {{ t('rules.visits') }}
          </span>
        </span>
        <Button
          v-if="canEdit"
          size="sm"
          @click="emit('rule', item.path)"
        >
          <Icon name="lucide:plus" />
          {{ t('rules.unmatched.rule') }}
        </Button>
      </li>
    </ul>
  </section>
</template>
