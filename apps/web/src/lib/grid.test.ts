import { describe, expect, it } from 'vitest'

import { type Cursor, type DraftRow, gridKey, type GridShape, pendingChanges } from './grid'

const shape: GridShape = { rows: 3, columns: ['text', 'text', 'toggle', 'fixed'], readOnly: false }
const at = (row: number, col: number, editing = false): Cursor => ({ row, col, editing })

describe('gridKey', () => {
  it('moves with the arrows and stops at the edges', () => {
    expect(gridKey(at(0, 0), { key: 'ArrowDown' }, shape)?.cursor).toEqual(at(1, 0))
    expect(gridKey(at(0, 0), { key: 'ArrowUp' }, shape)?.cursor).toEqual(at(0, 0))
    expect(gridKey(at(2, 3), { key: 'ArrowRight' }, shape)?.cursor).toEqual(at(2, 3))
  })

  it('opens the editor on Enter and commits with Enter, one row down', () => {
    expect(gridKey(at(1, 1), { key: 'Enter' }, shape)?.cursor).toEqual(at(1, 1, true))
    expect(gridKey(at(1, 1, true), { key: 'Enter' }, shape)).toEqual({ cursor: at(2, 1), effect: 'commit' })
    expect(gridKey(at(1, 1, true), { key: 'Escape' }, shape)).toEqual({ cursor: at(1, 1), effect: 'cancel' })
    expect(gridKey(at(1, 1, true), { key: 'a' }, shape)).toBeNull()
  })

  it('moves with Tab across rows, committing an open editor, and lets focus leave at the end', () => {
    expect(gridKey(at(0, 3), { key: 'Tab' }, shape)?.cursor).toEqual(at(1, 0))
    expect(gridKey(at(1, 0), { key: 'Tab', shiftKey: true }, shape)?.cursor).toEqual(at(0, 3))
    expect(gridKey(at(0, 1, true), { key: 'Tab' }, shape)).toEqual({ cursor: at(0, 2), effect: 'commit' })
    expect(gridKey(at(2, 3), { key: 'Tab' }, shape)).toBeNull()
  })

  it('flips toggles, leaves fixed cells alone and saves with Cmd+S or Ctrl+S', () => {
    expect(gridKey(at(0, 2), { key: ' ' }, shape)?.effect).toBe('toggle')
    expect(gridKey(at(0, 3), { key: 'Enter' }, shape)).toEqual({ cursor: at(0, 3) })
    expect(gridKey(at(0, 1, true), { key: 's', metaKey: true }, shape)).toEqual({ cursor: at(0, 1), effect: 'save' })
    expect(gridKey(at(0, 1), { key: 's', ctrlKey: true }, shape)?.effect).toBe('save')
  })

  it('reorders with Alt and the arrows, and edits nothing when read-only', () => {
    expect(gridKey(at(1, 0), { key: 'ArrowUp', altKey: true }, shape)).toEqual({ cursor: at(0, 0), effect: 'raise' })
    const readOnly = { ...shape, readOnly: true }
    expect(gridKey(at(1, 0), { key: 'Enter' }, readOnly)).toEqual({ cursor: at(1, 0) })
    expect(gridKey(at(1, 2), { key: ' ' }, readOnly)?.effect).toBeUndefined()
    expect(gridKey(at(1, 0), { key: 'ArrowUp', altKey: true }, readOnly)).toBeNull()
  })
})

describe('pendingChanges', () => {
  const values = { kind: 'exact', source: '/a', target: 'https://t.test/a', status: 301, keep_query: false, enabled: true } as const
  const saved = (id: string, position = 0, kind: 'exact' | 'regex' = 'exact'): DraftRow => ({
    key: id,
    id,
    saved: { ...values, kind },
    values: { ...values, kind },
    position,
    removed: false,
  })

  it('counts one change per touched row and one for a new pattern order', () => {
    const edited = { ...saved('e'), values: { ...values, target: 'https://t.test/b' } }
    const added: DraftRow = { key: 'n', id: null, saved: null, values, position: 0, removed: false }
    const removed = { ...saved('r'), removed: true }
    const changes = pendingChanges([saved('p2', 2, 'regex'), saved('p1', 1, 'regex'), edited, added, removed])
    expect(changes.updates).toEqual([{ row: edited, patch: { target: 'https://t.test/b' } }])
    expect(changes.creates).toEqual([added])
    expect(changes.removes).toEqual([removed])
    expect(changes.reordered).toBe(true)
    expect(changes.count).toBe(4)
  })

  it('finds nothing to save in untouched rows', () => {
    expect(pendingChanges([saved('p1', 1, 'regex'), saved('p2', 2, 'regex'), saved('a')]).count).toBe(0)
  })
})
