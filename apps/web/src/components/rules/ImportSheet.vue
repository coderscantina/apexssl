<script setup lang="ts">
import { useMutation, useQueryClient } from '@tanstack/vue-query'

import { rules } from '@/api/redirects'
import Notice from '@/components/app/Notice.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Sheet, SheetContent, SheetDescription, SheetTitle } from '@/components/ui/sheet'
import { domainsKey } from '@/composables/useDomains'
import type { ChangeKind, ReplaceResult } from '@/generated'
import { describeError } from '@/lib/errors'
import { changedFields, changeLine, changesNothing, problemPlace } from '@/lib/importDiff'
import { useI18n } from '@/plugins/i18n'

/**
 * Replaces a domain's rules from a CSV file in two steps: a dry run shows what would be added,
 * changed and removed (or which lines are wrong), then "Import the changes" writes it.
 */
const props = defineProps<{ domainId: string; domainName: string }>()
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const queryClient = useQueryClient()

const csv = ref('')
const fileName = ref('')
const preview = shallowRef<ReplaceResult | null>(null)
const imported = shallowRef<ReplaceResult | null>(null)

const dryRun = useMutation({
  mutationFn: () => rules.importCsv(props.domainId, csv.value, true),
  onSuccess: (result) => (preview.value = result),
})
const write = useMutation({
  mutationFn: () => rules.importCsv(props.domainId, csv.value, false),
  onSuccess: async (result) => {
    imported.value = result
    preview.value = null
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ['rules', props.domainId] }),
      queryClient.invalidateQueries({ queryKey: domainsKey }),
    ])
  },
})

watch(open, (isOpen) => {
  if (!isOpen) return
  csv.value = ''
  fileName.value = ''
  preview.value = null
  imported.value = null
  dryRun.reset()
  write.reset()
})

async function pick(event: Event) {
  const file = event.target instanceof HTMLInputElement ? event.target.files?.[0] : undefined
  if (!file) return
  fileName.value = file.name
  csv.value = await file.text()
  imported.value = null
  write.reset()
  dryRun.mutate()
}

const tone: Record<ChangeKind, string> = {
  added: 'bg-accent text-accent-foreground',
  changed: 'bg-fill-strong text-primary',
  removed: 'bg-problem text-problem-foreground',
}
const counts = computed(() =>
  preview.value
    ? ([
        ['added', preview.value.added],
        ['changed', preview.value.changed],
        ['removed', preview.value.removed],
      ] as const)
    : []
)
</script>

<template>
  <Sheet v-model:open="open">
    <SheetContent class="flex flex-col gap-0 overflow-y-auto px-6 pt-7 pb-8 sm:max-w-2xl sm:px-8">
      <SheetTitle class="pr-10 font-heading text-[2rem] leading-[1.1] font-extrabold">
        {{ t('rules.importSheet.title') }}
      </SheetTitle>
      <SheetDescription class="mt-3 text-muted">
        {{ t('rules.importSheet.lead', { domain: domainName }) }}
      </SheetDescription>

      <label
        class="mt-6 flex cursor-pointer flex-wrap items-center gap-4 rounded-panel border border-dashed border-hairline bg-surface p-5 transition-colors hover:bg-fill/50"
      >
        <span class="grid size-12 shrink-0 place-items-center rounded-control bg-fill">
          <Icon
            name="lucide:file-up"
            size="22"
          />
        </span>
        <span class="min-w-0 flex-1">
          <span class="block font-semibold">{{ fileName || t('rules.importSheet.file') }}</span>
          <span class="block text-sm text-muted">{{ t('rules.importSheet.format') }}</span>
        </span>
        <input
          type="file"
          accept=".csv,text/csv"
          class="sr-only"
          data-testid="import-file"
          @change="pick"
        />
      </label>

      <Notice
        v-if="dryRun.error.value || write.error.value"
        class="mt-5"
        :message="describeError(dryRun.error.value ?? write.error.value)"
      />

      <p
        v-if="imported"
        class="mt-6 flex items-center gap-2 text-lg font-semibold"
        role="status"
      >
        <Icon name="lucide:check" />
        {{ t('rules.importSheet.done', { added: imported.added, changed: imported.changed, removed: imported.removed }) }}
      </p>

      <template v-if="preview">
        <section
          v-if="preview.errors.length > 0"
          class="mt-6"
          data-testid="import-problems"
        >
          <h3 class="text-title">{{ t('rules.importSheet.problems') }}</h3>
          <ul class="mt-3 grid gap-2">
            <li
              v-for="problem in preview.errors"
              :key="`${problem.field}-${problem.message}`"
              class="rounded-control border border-problem-text/30 bg-problem-tint px-4 py-3"
            >
              <span class="font-semibold">
                {{
                  problemPlace(problem).line === null
                    ? t('rules.importSheet.whole', { column: problemPlace(problem).column })
                    : t('rules.importSheet.line', {
                        line: problemPlace(problem).line,
                        column: problemPlace(problem).column,
                      })
                }}:
              </span>
              {{ problem.message }}
            </li>
          </ul>
        </section>

        <template v-else>
          <div
            class="mt-6 grid grid-cols-3 gap-3"
            data-testid="import-counts"
          >
            <div
              v-for="[kind, count] in counts"
              :key="kind"
              class="rounded-panel bg-surface p-4"
            >
              <p class="text-display leading-none font-extrabold tabular-nums">{{ count }}</p>
              <p class="mt-2 text-muted">{{ t(`rules.importSheet.${kind}`) }}</p>
            </div>
          </div>
          <p class="mt-3 text-muted">
            {{ t('rules.importSheet.unchanged', { count: preview.unchanged }) }}
            <template v-if="preview.default_changed">{{ t('rules.importSheet.defaultChanged') }}</template>
          </p>
          <p
            v-if="changesNothing(preview)"
            class="mt-6 text-lg font-semibold"
          >
            {{ t('rules.importSheet.nothing') }}
          </p>
          <ul
            v-else
            class="mt-5 max-h-96 divide-y divide-hairline overflow-y-auto rounded-panel border border-hairline bg-surface"
            data-testid="import-changes"
          >
            <li
              v-for="change in preview.changes"
              :key="`${change.kind}-${change.source}`"
              class="flex items-start gap-3 px-4 py-3"
            >
              <span
                class="mt-0.5 shrink-0 rounded-md px-2 py-0.5 text-xs font-semibold select-none"
                :class="tone[change.change]"
              >
                {{ t(`rules.importSheet.${change.change}`) }}
              </span>
              <span class="min-w-0 flex-1 font-mono text-sm [overflow-wrap:anywhere]">
                <span class="text-primary">{{ changeLine(change).source }}</span>
                <template v-if="change.change !== 'changed'">
                  <span class="text-muted"> → </span>
                  <span :class="change.change === 'removed' ? 'text-muted line-through' : undefined">
                    {{ changeLine(change).target }}
                  </span>
                </template>
                <span
                  v-for="diff in changedFields(change)"
                  :key="diff.field"
                  class="block text-muted"
                >
                  {{ diff.field }}: <span class="line-through">{{ diff.before }}</span> → <span class="text-primary">{{ diff.after }}</span>
                </span>
              </span>
            </li>
          </ul>
          <p
            v-if="preview.changes_truncated"
            class="mt-2 text-sm text-muted"
          >
            {{ t('rules.importSheet.truncated') }}
          </p>
          <Button
            v-if="!changesNothing(preview)"
            variant="accent"
            size="lg"
            class="mt-6 self-start"
            :loading="write.isPending.value"
            @click="write.mutate()"
          >
            {{ t('rules.importSheet.submit') }}
          </Button>
        </template>
      </template>
    </SheetContent>
  </Sheet>
</template>
