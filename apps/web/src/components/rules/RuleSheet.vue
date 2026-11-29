<script setup lang="ts">
import { useMutation, useQueryClient } from '@tanstack/vue-query'

import { rules } from '@/api/redirects'
import ConfirmDialog from '@/components/app/ConfirmDialog.vue'
import FieldError from '@/components/app/FieldError.vue'
import Notice from '@/components/app/Notice.vue'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { segmentedItem, segmentedTrack } from '@/components/ui/segmented'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Sheet, SheetContent, SheetDescription, SheetTitle } from '@/components/ui/sheet'
import { Switch } from '@/components/ui/switch'
import { domainsKey } from '@/composables/useDomains'
import type { Rule, RuleInput, RuleKind } from '@/generated'
import { describeError, fieldOf } from '@/lib/errors'
import { kindLabels, prefixBase } from '@/lib/rules'
import { useI18n } from '@/plugins/i18n'

/**
 * Adds or changes one rule, asking in the words of its sentence. A prefix rule is entered by its
 * base ("/blog/") and "Keep the rest of the link"; the `/*` the API wants is added on save.
 */
const props = defineProps<{ domainId: string; rule: Rule | null; startPath?: string | null }>()
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const queryClient = useQueryClient()

const kinds: readonly RuleKind[] = ['exact', 'prefix', 'regex']
const statuses = [301, 302, 307, 308] as const
type Status = (typeof statuses)[number]
const isStatus = (value: unknown): value is Status => statuses.some((status) => status === value)

const form = reactive({
  kind: 'exact' as RuleKind,
  source: '',
  target: '',
  keepRest: false,
  keepQuery: false,
  status: 301 as Status,
  enabled: true,
})

function fill() {
  const rule = props.rule
  const keepRest = rule?.kind === 'prefix' && rule.target.endsWith('/*')
  Object.assign(form, {
    kind: rule?.kind ?? 'exact',
    source: rule ? (rule.kind === 'prefix' ? prefixBase(rule.source) : rule.source) : (props.startPath ?? ''),
    target: rule ? (keepRest ? rule.target.slice(0, -1) : rule.target) : '',
    keepRest,
    keepQuery: rule?.keep_query ?? false,
    status: rule?.status ?? 301,
    enabled: rule?.enabled ?? true,
  })
  save.reset()
}
watch(open, (isOpen) => isOpen && fill())

function input(): RuleInput {
  const source = form.source.trim()
  const target = form.target.trim()
  if (form.kind !== 'prefix') {
    return { kind: form.kind, source, target, status: form.status, keep_query: form.keepQuery, enabled: form.enabled }
  }
  const base = source.replace(/\*$/, '')
  const bare = target.replace(/\*$/, '')
  return {
    kind: 'prefix',
    source: `${base.endsWith('/') ? base : `${base}/`}*`,
    target: form.keepRest ? `${bare.endsWith('/') ? bare : `${bare}/`}*` : bare,
    status: form.status,
    keep_query: form.keepQuery,
    enabled: form.enabled,
  }
}

const refresh = () =>
  Promise.all([
    queryClient.invalidateQueries({ queryKey: ['rules', props.domainId] }),
    queryClient.invalidateQueries({ queryKey: domainsKey }),
  ])

const save = useMutation({
  mutationFn: () =>
    props.rule ? rules.update(props.domainId, props.rule.id, input()) : rules.create(props.domainId, input()),
  onSuccess: async () => {
    await refresh()
    open.value = false
  },
})
const field = computed(() => fieldOf(save.error.value, { rule_exists: 'source' }))
const errorOn = (name: string) => (field.value === name ? describeError(save.error.value) : null)

const removing = ref(false)
const remove = useMutation({
  mutationFn: (rule: Rule) => rules.remove(props.domainId, rule.id),
  onSuccess: async () => {
    removing.value = false
    open.value = false
    await refresh()
  },
})
</script>

<template>
  <Sheet v-model:open="open">
    <SheetContent class="flex flex-col gap-0 overflow-y-auto px-6 pt-7 pb-8 sm:max-w-lg sm:px-8">
      <SheetTitle class="pr-10 font-heading text-[2rem] leading-[1.1] font-extrabold">
        {{ rule ? t('rules.sheet.editTitle') : t('rules.sheet.addTitle') }}
      </SheetTitle>
      <SheetDescription class="sr-only">{{ t('rules.sheet.kind') }}</SheetDescription>

      <form
        class="mt-6 grid gap-6"
        @submit.prevent="save.mutate()"
      >
        <div>
          <p class="mb-3 font-semibold select-none">{{ t('rules.sheet.kind') }}</p>
          <div
            role="radiogroup"
            :aria-label="t('rules.sheet.kind')"
            :class="segmentedTrack"
          >
            <button
              v-for="kind in kinds"
              :key="kind"
              type="button"
              role="radio"
              :aria-checked="form.kind === kind"
              :class="segmentedItem({ size: 'md' })"
              @click="form.kind = kind"
            >
              {{ t(kindLabels[kind]) }}
            </button>
          </div>
          <p class="mt-2 text-muted">{{ t(`rules.sheet.kindHelp.${form.kind}`) }}</p>
        </div>

        <div>
          <label
            for="rule-source"
            class="block font-semibold"
          >
            {{ t(`rules.sheet.source.${form.kind}`) }}
          </label>
          <Input
            id="rule-source"
            v-model="form.source"
            required
            :maxlength="form.kind === 'regex' ? 1024 : 2048"
            autocapitalize="off"
            spellcheck="false"
            :placeholder="form.kind === 'regex' ? '^/p/(\\d+)$' : form.kind === 'prefix' ? '/blog/' : '/contact'"
            :aria-invalid="errorOn('source') !== null || undefined"
            class="mt-2 h-14 font-mono text-lg"
          />
          <FieldError :message="errorOn('source')" />
        </div>

        <div>
          <label
            for="rule-target"
            class="block font-semibold"
          >
            {{ t('rules.sheet.target') }}
          </label>
          <Input
            id="rule-target"
            v-model="form.target"
            required
            type="url"
            maxlength="2048"
            placeholder="https://www.example.com/"
            :aria-invalid="errorOn('target') !== null || undefined"
            class="mt-2 h-14 font-mono text-lg"
          />
          <FieldError :message="errorOn('target')" />
        </div>

        <label
          v-if="form.kind === 'prefix'"
          class="flex cursor-pointer items-center gap-4"
        >
          <Switch v-model="form.keepRest" />
          <span class="font-semibold">{{ t('rules.sheet.keepRest') }}</span>
        </label>
        <label class="flex cursor-pointer items-center gap-4">
          <Switch v-model="form.keepQuery" />
          <span class="font-semibold">{{ t('rules.sheet.keepQuery') }}</span>
        </label>
        <label class="flex cursor-pointer items-center gap-4">
          <Switch v-model="form.enabled" />
          <span class="font-semibold">{{ t('rules.sheet.enabled') }}</span>
        </label>

        <div>
          <label
            for="rule-status"
            class="block font-semibold"
          >
            {{ t('rules.sheet.status') }}
          </label>
          <Select
            :model-value="form.status"
            @update:model-value="(value) => isStatus(value) && (form.status = value)"
          >
            <SelectTrigger
              id="rule-status"
              class="mt-2 h-14 w-full bg-surface text-base"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="status in statuses"
                :key="status"
                :value="status"
                class="text-base"
              >
                {{ t(`domainSettings.statuses.${status}`) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <Notice
          v-if="save.error.value && field !== 'source' && field !== 'target'"
          :message="describeError(save.error.value)"
        />

        <div class="flex flex-wrap items-center gap-3">
          <Button
            type="submit"
            variant="accent"
            size="lg"
            :loading="save.isPending.value"
          >
            {{ t('rules.sheet.save') }}
          </Button>
          <Button
            v-if="rule"
            type="button"
            variant="ghost"
            class="ml-auto"
            @click="(remove.reset(), (removing = true))"
          >
            {{ t('rules.sheet.remove') }}
          </Button>
        </div>
      </form>

      <ConfirmDialog
        v-if="rule"
        v-model:open="removing"
        :title="t('rules.removeTitle')"
        :body="t('rules.removeBody')"
        :confirm="t('actions.remove')"
        :loading="remove.isPending.value"
        :error="remove.error.value ? describeError(remove.error.value) : null"
        @confirm="remove.mutate(rule)"
      />
    </SheetContent>
  </Sheet>
</template>
