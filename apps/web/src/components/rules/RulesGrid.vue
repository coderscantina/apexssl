<script setup lang="ts">
import { useQueryClient } from '@tanstack/vue-query'
import { useEventListener } from '@vueuse/core'

import { ApiError } from '@/api'
import { rules as rulesApi } from '@/api/redirects'
import Notice from '@/components/app/Notice.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { domainsKey } from '@/composables/useDomains'
import type { Rule, RuleKind } from '@/generated'
import { describeError } from '@/lib/errors'
import {
  type ColumnKind,
  type Cursor,
  type DraftRow,
  gridKey,
  pendingChanges,
  type RuleFields,
} from '@/lib/grid'
import { shortUrl } from '@/lib/rules'
import { cn } from '@/lib/utils'
import { useI18n } from '@/plugins/i18n'

/**
 * Every rule as one spreadsheet row: Enter edits, Tab moves, Cmd+S saves, pattern rules drag
 * into order. Edits stay local until Save, which writes them one call at a time and stops at
 * the first refusal, showing it on its cell. Rows not saved yet show on top, newest first, and
 * stay visible whatever the filter, so a row added to a long list is where you look.
 */
const props = defineProps<{
  domainId: string
  rules: Rule[]
  canEdit: boolean
  kind: RuleKind | null
  search: string
}>()
const unsaved = defineModel<number>('unsaved', { required: true })

const { t, tc } = useI18n()
const queryClient = useQueryClient()

type Field = 'kind' | 'source' | 'target' | 'status' | 'keep_query' | 'enabled' | 'hits'
const columns: { field: Field; kind: ColumnKind }[] = [
  { field: 'kind', kind: 'text' },
  { field: 'source', kind: 'text' },
  { field: 'target', kind: 'text' },
  { field: 'status', kind: 'text' },
  { field: 'keep_query', kind: 'toggle' },
  { field: 'enabled', kind: 'toggle' },
  { field: 'hits', kind: 'fixed' },
]
const headers: Record<Field, string> = {
  kind: t('rules.grid.columns.kind'),
  source: t('rules.grid.columns.source'),
  target: t('rules.grid.columns.target'),
  status: t('rules.grid.columns.status'),
  keep_query: t('rules.grid.columns.keepQuery'),
  enabled: t('rules.grid.columns.enabled'),
  hits: t('rules.grid.columns.visits'),
}
const kinds: readonly RuleKind[] = ['exact', 'prefix', 'regex']
const statuses = [301, 302, 307, 308] as const
/** The options of the two columns that edit with a select. */
const choices = {
  kind: kinds.map((kind) => ({ value: kind, label: t(`rules.kindShort.${kind}`) })),
  status: statuses.map((status) => ({ value: String(status), label: String(status) })),
}

const fieldsOf = (rule: Rule): RuleFields => ({
  kind: rule.kind,
  source: rule.source,
  target: rule.target,
  status: rule.status,
  keep_query: rule.keep_query,
  enabled: rule.enabled,
})
const hitsById = computed(() => new Map(props.rules.map((rule) => [rule.id, rule.hits])))

/** The server's order: single links, then sections, then patterns by position. */
const fromRules = (list: Rule[]): DraftRow[] =>
  list.map((rule) => ({
    key: rule.id,
    id: rule.id,
    saved: fieldsOf(rule),
    values: fieldsOf(rule),
    position: rule.position,
    removed: false,
  }))

const rows = ref<DraftRow[]>(fromRules(props.rules))
const changes = computed(() => pendingChanges(rows.value))
watch(
  () => changes.value.count,
  (count) => (unsaved.value = count),
  { immediate: true }
)
/** Fresh rules from the server replace the rows, unless they hold edits. */
watch(
  () => props.rules,
  (list) => {
    if (changes.value.count === 0) rows.value = fromRules(list)
  }
)

/**
 * The rows as shown: new ones first, newest on top, then the saved ones in the server's order.
 * `rows` keeps new rows last, which is where Save puts them: a new pattern rule runs after the
 * others until it is dragged.
 */
const ordered = computed(() => [
  ...rows.value.filter((row) => row.id === null).reverse(),
  ...rows.value.filter((row) => row.id !== null),
])
const visible = computed(() => {
  const needle = props.search.trim().toLowerCase()
  return ordered.value.filter(
    (row) =>
      row.id === null ||
      ((!props.kind || row.values.kind === props.kind) &&
        (!needle || row.values.source.toLowerCase().includes(needle) || row.values.target.toLowerCase().includes(needle)))
  )
})

const cursor = ref<Cursor>({ row: 0, col: 1, editing: false })
const draft = ref('')
const problem = ref<{ key: string; field: string | null; message: string } | null>(null)
const table = useTemplateRef<HTMLTableElement>('table')

const shape = computed(() => ({
  rows: visible.value.length,
  columns: columns.map((column) => column.kind),
  readOnly: !props.canEdit,
}))

const isDirty = (row: DraftRow, field: Field) =>
  field !== 'hits' && (row.saved === null || row.saved[field] !== row.values[field])

function cellText(row: DraftRow, field: Field): string {
  switch (field) {
    case 'kind':
      return t(`rules.kindShort.${row.values.kind}`)
    case 'target':
      return shortUrl(row.values.target)
    case 'hits':
      return row.id ? (hitsById.value.get(row.id) ?? 0).toLocaleString('en') : ''
    case 'keep_query':
    case 'enabled':
      return ''
    default:
      return String(row.values[field])
  }
}

async function focusCell() {
  await nextTick()
  const { row, col, editing } = cursor.value
  const selector = editing ? `[data-editor="${row}-${col}"]` : `[data-cell="${row}-${col}"]`
  const element = table.value?.querySelector<HTMLElement>(selector)
  element?.focus()
  if (editing && element instanceof HTMLInputElement) element.select()
}

function startEdit() {
  const row = visible.value[cursor.value.row]
  const column = columns[cursor.value.col]
  if (!row || !column || column.field === 'hits' || column.kind !== 'text') return
  draft.value = String(row.values[column.field])
  cursor.value = { ...cursor.value, editing: true }
}

function commit() {
  const row = visible.value[cursor.value.row]
  const field = columns[cursor.value.col]?.field
  if (!row || !field) return
  const value = draft.value
  if (field === 'source' || field === 'target') row.values[field] = value.trim()
  const kind = kinds.find((option) => option === value)
  if (field === 'kind' && kind) row.values.kind = kind
  if (field === 'status') {
    const status = statuses.find((code) => String(code) === value)
    if (status) row.values.status = status
  }
}

/** A toggle column's value, false for any other column. */
const flag = (row: DraftRow, field: Field): boolean =>
  field === 'keep_query' || field === 'enabled' ? row.values[field] : false

function toggle(row: DraftRow | undefined, field: Field | undefined) {
  if (!row || !props.canEdit || row.removed) return
  if (field === 'keep_query' || field === 'enabled') row.values[field] = !row.values[field]
}

/** Swaps a pattern row with the pattern row above (`-1`) or below (`1`) it. */
function shift(row: DraftRow | undefined, by: -1 | 1) {
  if (!row || row.values.kind !== 'regex') return
  const patterns = rows.value.filter((item) => item.values.kind === 'regex')
  const other = patterns[patterns.indexOf(row) + by]
  if (!other) return
  const list = [...rows.value]
  const a = list.indexOf(row)
  const b = list.indexOf(other)
  list[a] = other
  list[b] = row
  rows.value = list
}

function onKeydown(event: KeyboardEvent) {
  const step = gridKey(cursor.value, event, shape.value)
  if (!step) return
  // Cmd+S is the window's to save; the grid only closes its editor first.
  if (step.effect !== 'save') event.preventDefault()
  const row = visible.value[cursor.value.row]
  if (step.effect === 'commit' || step.effect === 'save') {
    if (cursor.value.editing) commit()
  }
  if (step.effect === 'toggle') toggle(row, columns[cursor.value.col]?.field)
  if (step.effect === 'raise' || step.effect === 'lower') {
    shift(row, step.effect === 'raise' ? -1 : 1)
    const at = row ? visible.value.indexOf(row) : -1
    cursor.value = { ...cursor.value, row: at === -1 ? cursor.value.row : at }
    void focusCell()
    return
  }
  if (step.cursor.editing && !cursor.value.editing) {
    cursor.value = { ...step.cursor, editing: false }
    startEdit()
  } else {
    cursor.value = step.cursor
  }
  void focusCell()
}

function place(row: number, col: number, edit = false) {
  if (cursor.value.editing) commit()
  cursor.value = { row, col, editing: false }
  if (edit && props.canEdit) startEdit()
  void focusCell()
}

let added = 0
function addRow() {
  const row: DraftRow = {
    key: `new-${++added}`,
    id: null,
    saved: null,
    values: { kind: props.kind ?? 'exact', source: '', target: '', status: 301, keep_query: false, enabled: true },
    position: 0,
    removed: false,
  }
  rows.value = [...rows.value, row]
  // `visible` holds the reactive copy of `row`, so look it up by key.
  place(
    visible.value.findIndex((item) => item.key === row.key),
    1,
    true
  )
}

function removeRow(row: DraftRow) {
  if (row.id === null) rows.value = rows.value.filter((item) => item !== row)
  else row.removed = !row.removed
}

function discard() {
  rows.value = fromRules(props.rules)
  problem.value = null
  cursor.value = { row: 0, col: 1, editing: false }
}

const saving = ref(false)
async function save() {
  if (cursor.value.editing) {
    commit()
    cursor.value = { ...cursor.value, editing: false }
  }
  const pending = changes.value
  if (saving.value || pending.count === 0) return
  saving.value = true
  problem.value = null
  let current: DraftRow | null = null
  try {
    for (const row of pending.removes) {
      current = row
      await rulesApi.remove(props.domainId, row.id ?? '')
      rows.value = rows.value.filter((item) => item !== row)
    }
    for (const { row, patch } of pending.updates) {
      current = row
      const rule = await rulesApi.update(props.domainId, row.id ?? '', patch)
      Object.assign(row, { saved: fieldsOf(rule), values: fieldsOf(rule), position: rule.position })
    }
    for (const row of pending.creates) {
      current = row
      const rule = await rulesApi.create(props.domainId, row.values)
      Object.assign(row, { id: rule.id, saved: fieldsOf(rule), values: fieldsOf(rule), position: rule.position })
    }
    current = null
    const patterns = rows.value.filter((row) => row.id !== null && row.values.kind === 'regex')
    if (patterns.some((row, index) => row.position !== index + 1)) {
      await rulesApi.order(props.domainId, patterns.map((row) => row.id ?? ''))
      patterns.forEach((row, index) => (row.position = index + 1))
    }
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ['rules', props.domainId] }),
      queryClient.invalidateQueries({ queryKey: domainsKey }),
    ])
  } catch (error) {
    const field = error instanceof ApiError ? (error.body.field ?? (error.code === 'rule_exists' ? 'source' : null)) : null
    problem.value = { key: current?.key ?? '', field, message: describeError(error) }
    if (current) {
      const at = visible.value.indexOf(current)
      const col = columns.findIndex((column) => column.field === field)
      if (at !== -1) place(at, col === -1 ? 1 : col)
    }
  } finally {
    saving.value = false
  }
}

useEventListener(window, 'keydown', (event: KeyboardEvent) => {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 's') {
    event.preventDefault()
    if (props.canEdit) void save()
  }
})

onBeforeRouteLeave(() => changes.value.count === 0 || window.confirm(t('rules.grid.leave')))

const problemRow = computed(() => {
  const key = problem.value?.key
  const at = ordered.value.findIndex((row) => row.key === key)
  return at === -1 ? null : at + 1
})

const dragged = ref<DraftRow | null>(null)
function drop(target: DraftRow) {
  const row = dragged.value
  dragged.value = null
  if (!row || row === target || target.values.kind !== 'regex') return
  const list = rows.value.filter((item) => item !== row)
  const at = list.indexOf(target)
  const before = rows.value.indexOf(row) > rows.value.indexOf(target)
  list.splice(before ? at : at + 1, 0, row)
  rows.value = list
}

const saveKey = /Mac|iPhone|iPad/.test(navigator.userAgent) ? '⌘S' : 'Ctrl+S'
const patternNumber = (row: DraftRow) =>
  rows.value.filter((item) => item.values.kind === 'regex' && !item.removed).indexOf(row) + 1
</script>

<template>
  <div
    class="overflow-hidden rounded-panel border border-hairline bg-card"
    data-testid="rules-grid"
  >
    <div class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-hairline px-4 py-3 sm:px-5">
      <span
        class="font-semibold tabular-nums"
        :class="changes.count > 0 ? 'text-accent-text' : 'text-muted'"
        data-testid="unsaved-count"
      >
        {{ tc('rules.grid.unsaved', changes.count) }}
      </span>
      <span class="text-sm text-muted select-none max-md:hidden">{{ t('rules.grid.hint', { save: saveKey }) }}</span>
      <div
        v-if="canEdit"
        class="ml-auto flex items-center gap-2"
      >
        <Button
          variant="ghost"
          size="sm"
          @click="addRow"
        >
          <Icon name="lucide:plus" />
          {{ t('rules.grid.addRow') }}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          :disabled="changes.count === 0 || saving"
          @click="discard"
        >
          {{ t('actions.discard') }}
        </Button>
        <Button
          variant="accent"
          size="sm"
          :disabled="changes.count === 0"
          :loading="saving"
          @click="save"
        >
          {{ t('actions.save') }}
        </Button>
      </div>
    </div>
    <Notice
      v-if="problem"
      class="m-3"
      :message="problemRow ? t('rules.grid.rowProblem', { row: problemRow, message: problem.message }) : problem.message"
    />
    <div class="max-h-[70vh] overflow-auto">
      <table
        ref="table"
        role="grid"
        :aria-label="t('nav.rules')"
        :aria-readonly="!canEdit || undefined"
        class="w-full min-w-[56rem] border-collapse text-sm"
        @keydown="onKeydown"
      >
        <thead class="sticky top-0 z-10 bg-card">
          <tr class="border-b border-hairline text-left text-xs text-muted select-none">
            <th
              scope="col"
              class="h-10 w-16 px-3 font-medium"
            >
              {{ t('rules.grid.columns.position') }}
            </th>
            <th
              v-for="column in columns"
              :key="column.field"
              scope="col"
              class="h-10 px-3 font-medium"
              :class="[
                column.field === 'hits' && 'w-24 text-right',
                column.kind === 'toggle' && 'w-18 text-center',
                column.field === 'kind' && 'w-28',
                column.field === 'target' && 'w-[36%]',
                column.field === 'status' && 'w-20',
              ]"
            >
              {{ headers[column.field] }}
            </th>
            <th
              scope="col"
              class="w-12"
            >
              <span class="sr-only">{{ t('rules.grid.removeRow') }}</span>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(row, rowIndex) in visible"
            :key="row.key"
            class="border-b border-hairline last:border-b-0"
            :class="[
              row.id === null && 'bg-accent-tint',
              row.removed && 'text-muted line-through',
              dragged === row && 'opacity-50',
            ]"
            data-testid="grid-row"
            @dragover="row.values.kind === 'regex' && dragged && $event.preventDefault()"
            @drop.prevent="drop(row)"
          >
            <td
              role="rowheader"
              class="h-11 px-3 text-muted tabular-nums"
            >
              <span
                v-if="row.values.kind === 'regex' && canEdit && !row.removed"
                draggable="true"
                class="inline-flex cursor-grab items-center gap-1"
                :title="t('rules.grid.drag')"
                data-testid="drag-handle"
                @dragstart="dragged = row"
                @dragend="dragged = null"
              >
                <Icon
                  name="lucide:grip-vertical"
                  size="14"
                />
                {{ patternNumber(row) }}
              </span>
              <span v-else-if="row.values.kind === 'regex'">{{ patternNumber(row) }}</span>
            </td>
            <td
              v-for="(column, colIndex) in columns"
              :key="column.field"
              :data-cell="`${rowIndex}-${colIndex}`"
              :tabindex="cursor.row === rowIndex && cursor.col === colIndex ? 0 : -1"
              role="gridcell"
              :aria-selected="cursor.row === rowIndex && cursor.col === colIndex"
              :aria-invalid="(problem?.key === row.key && problem.field === column.field) || undefined"
              :class="
                cn(
                  'relative h-11 max-w-0 px-3 outline-none',
                  (column.field === 'source' || column.field === 'target') && 'font-mono',
                  column.field === 'hits' && 'text-right tabular-nums',
                  column.kind === 'toggle' && 'text-center',
                  column.field === 'status' && 'tabular-nums',
                  cursor.row === rowIndex && cursor.col === colIndex && 'ring-2 ring-accent ring-inset',
                  problem?.key === row.key && problem.field === column.field && 'bg-problem-tint ring-2 ring-problem-text ring-inset'
                )
              "
              @click="place(rowIndex, colIndex)"
              @dblclick="column.kind === 'toggle' ? undefined : place(rowIndex, colIndex, true)"
            >
              <template v-if="cursor.editing && cursor.row === rowIndex && cursor.col === colIndex">
                <select
                  v-if="column.field === 'kind' || column.field === 'status'"
                  v-model="draft"
                  :data-editor="`${rowIndex}-${colIndex}`"
                  class="absolute inset-0.5 rounded-md bg-surface px-2 text-primary outline-2 outline-accent"
                  @change="(commit(), (cursor = { ...cursor, editing: false }), focusCell())"
                >
                  <option
                    v-for="option in column.field === 'kind' ? choices.kind : choices.status"
                    :key="option.value"
                    :value="option.value"
                  >
                    {{ option.label }}
                  </option>
                </select>
                <input
                  v-else
                  v-model="draft"
                  :data-editor="`${rowIndex}-${colIndex}`"
                  :aria-label="headers[column.field]"
                  class="absolute inset-0.5 rounded-md bg-surface px-2.5 font-mono text-primary outline-2 outline-accent"
                  spellcheck="false"
                  autocapitalize="off"
                  @blur="cursor.editing && (commit(), (cursor = { ...cursor, editing: false }))"
                />
              </template>
              <template v-else-if="column.kind === 'toggle'">
                <button
                  type="button"
                  tabindex="-1"
                  class="inline-grid size-7 place-items-center rounded-md"
                  :class="canEdit ? 'cursor-pointer hover:bg-fill' : 'cursor-default'"
                  :aria-label="headers[column.field]"
                  :aria-pressed="flag(row, column.field)"
                  @click.stop="(place(rowIndex, colIndex), toggle(row, column.field))"
                >
                  <Icon
                    v-if="flag(row, column.field)"
                    name="lucide:check"
                    size="16"
                  />
                  <span
                    v-else
                    class="text-faint"
                    >-</span
                  >
                </button>
              </template>
              <span
                v-else
                class="block truncate"
                :class="column.field === 'kind' && 'font-semibold'"
                :title="column.field === 'source' || column.field === 'target' ? row.values[column.field] : undefined"
              >
                {{ cellText(row, column.field) }}
              </span>
              <span
                v-if="isDirty(row, column.field) && row.saved !== null"
                class="absolute top-1.5 right-1.5 size-1.5 rounded-full bg-accent"
                aria-hidden="true"
              />
            </td>
            <td class="px-1 text-center">
              <button
                v-if="canEdit"
                type="button"
                tabindex="-1"
                class="inline-grid size-8 cursor-pointer place-items-center rounded-md text-muted hover:bg-fill hover:text-primary"
                :aria-label="row.removed ? t('rules.grid.restoreRow') : t('rules.grid.removeRow')"
                @click="removeRow(row)"
              >
                <Icon
                  :name="row.removed ? 'lucide:undo-2' : 'lucide:trash-2'"
                  size="16"
                />
              </button>
            </td>
          </tr>
          <tr v-if="visible.length === 0">
            <td
              :colspan="columns.length + 2"
              class="h-24 px-4 text-center text-base text-muted"
            >
              {{ rows.length === 0 ? t('rules.empty') : t('rules.noMatch') }}
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
