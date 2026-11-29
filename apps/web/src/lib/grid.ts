/**
 * The dense rules grid's keyboard, as a pure function: spreadsheet keys in, the next cursor and
 * what the grid should do out. The grid component owns the values; this owns where the cursor is.
 */

/** `text` cells open an editor, `toggle` cells flip on Enter or Space, `fixed` cells only show. */
export type ColumnKind = 'text' | 'toggle' | 'fixed'

export interface GridShape {
  rows: number
  columns: readonly ColumnKind[]
  readOnly: boolean
}

export interface Cursor {
  row: number
  col: number
  editing: boolean
}

export interface GridKey {
  key: string
  shiftKey?: boolean
  altKey?: boolean
  metaKey?: boolean
  ctrlKey?: boolean
}

/**
 * `commit` keeps the open editor's value, `cancel` drops it, `toggle` flips the cell, `save`
 * writes every unsaved change (after committing an open editor), `raise` and `lower` move the
 * row one place up or down.
 */
export type GridEffect = 'commit' | 'cancel' | 'toggle' | 'save' | 'raise' | 'lower'

export interface GridStep {
  cursor: Cursor
  effect?: GridEffect
}

const clamp = (value: number, max: number) => Math.min(Math.max(value, 0), Math.max(max, 0))

/** The cell `step` places away in reading order, or null past either end. */
function across(cursor: Cursor, shape: GridShape, step: 1 | -1): Cursor | null {
  const width = shape.columns.length
  const index = cursor.row * width + cursor.col + step
  if (index < 0 || index >= shape.rows * width) return null
  return { row: Math.floor(index / width), col: index % width, editing: false }
}

/**
 * The step for one key press, or null when the grid leaves the key to the browser: typing in an
 * open editor, and Tab past the last cell so focus can leave the grid.
 */
export function gridKey(cursor: Cursor, key: GridKey, shape: GridShape): GridStep | null {
  if ((key.metaKey || key.ctrlKey) && key.key.toLowerCase() === 's') {
    return { cursor: { ...cursor, editing: false }, effect: 'save' }
  }

  if (cursor.editing) {
    switch (key.key) {
      case 'Enter':
        return { cursor: { ...cursor, row: clamp(cursor.row + 1, shape.rows - 1), editing: false }, effect: 'commit' }
      case 'Tab': {
        const next = across(cursor, shape, key.shiftKey ? -1 : 1)
        return { cursor: next ?? { ...cursor, editing: false }, effect: 'commit' }
      }
      case 'Escape':
        return { cursor: { ...cursor, editing: false }, effect: 'cancel' }
      default:
        return null
    }
  }

  const kind = shape.columns[cursor.col] ?? 'fixed'
  const move = (row: number, col: number): GridStep => ({
    cursor: { row: clamp(row, shape.rows - 1), col: clamp(col, shape.columns.length - 1), editing: false },
  })

  switch (key.key) {
    case 'ArrowUp':
      if (key.altKey) return shape.readOnly ? null : { cursor: move(cursor.row - 1, cursor.col).cursor, effect: 'raise' }
      return move(cursor.row - 1, cursor.col)
    case 'ArrowDown':
      if (key.altKey) return shape.readOnly ? null : { cursor: move(cursor.row + 1, cursor.col).cursor, effect: 'lower' }
      return move(cursor.row + 1, cursor.col)
    case 'ArrowLeft':
      return move(cursor.row, cursor.col - 1)
    case 'ArrowRight':
      return move(cursor.row, cursor.col + 1)
    case 'Home':
      return move(cursor.row, 0)
    case 'End':
      return move(cursor.row, shape.columns.length - 1)
    case 'Tab': {
      const next = across(cursor, shape, key.shiftKey ? -1 : 1)
      return next ? { cursor: next } : null
    }
    case 'Enter':
    case 'F2':
    case ' ':
      if (shape.readOnly || kind === 'fixed') return { cursor }
      if (kind === 'toggle') return { cursor, effect: 'toggle' }
      return key.key === ' ' ? { cursor } : { cursor: { ...cursor, editing: true } }
    default:
      return null
  }
}

/** A rule's editable values, every field present. */
export interface RuleFields {
  kind: 'exact' | 'prefix' | 'regex'
  source: string
  target: string
  status: 301 | 302 | 307 | 308
  keep_query: boolean
  enabled: boolean
}

/** One row of the grid: a saved rule with its edits, or a new one (`id` null). */
export interface DraftRow {
  key: string
  id: string | null
  saved: RuleFields | null
  values: RuleFields
  /** The saved position among pattern rules, 0 for other rules and new rows. */
  position: number
  removed: boolean
}

export interface PendingChanges {
  removes: DraftRow[]
  updates: { row: DraftRow; patch: Partial<RuleFields> }[]
  creates: DraftRow[]
  /** The pattern rules were dragged into another order. */
  reordered: boolean
  /** What the grid shows beside Discard and Save: one per touched row, one for a new order. */
  count: number
}

const fields = ['kind', 'source', 'target', 'status', 'keep_query', 'enabled'] as const

/** What Save would write, worked out from the rows as they stand. */
export function pendingChanges(rows: readonly DraftRow[]): PendingChanges {
  const removes = rows.filter((row) => row.removed && row.id !== null)
  const creates = rows.filter((row) => !row.removed && row.id === null)
  const updates = rows.flatMap((row) => {
    if (row.removed || !row.saved) return []
    const saved = row.saved
    const patch: Partial<RuleFields> = Object.fromEntries(
      fields.filter((field) => row.values[field] !== saved[field]).map((field) => [field, row.values[field]])
    )
    return Object.keys(patch).length > 0 ? [{ row, patch }] : []
  })
  const regex = rows.filter((row) => !row.removed && row.id !== null && row.saved?.kind === 'regex')
  const reordered = regex.some((row, index) => index > 0 && row.position < (regex[index - 1]?.position ?? 0))
  return {
    removes,
    updates,
    creates,
    reordered,
    count: removes.length + updates.length + creates.length + (reordered ? 1 : 0),
  }
}

