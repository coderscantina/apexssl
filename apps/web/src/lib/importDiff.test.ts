import { describe, expect, it } from 'vitest'

import type { ReplaceResult, RuleChange } from '@/generated'

import { changedFields, changeLine, changesNothing, problemPlace } from './importDiff'

const values = { target: 'https://t.test/a', status: 301, keep_query: false, enabled: true } as const

describe('import diff', () => {
  it('points a problem at its line in the file, counting the header', () => {
    expect(problemPlace({ field: 'rules[0].source' })).toEqual({ line: 2, column: 'source' })
    expect(problemPlace({ field: 'rules[12].target' })).toEqual({ line: 14, column: 'target' })
    expect(problemPlace({ field: 'body' })).toEqual({ line: null, column: 'body' })
  })

  it('lists only the values a changed rule changes', () => {
    const change: RuleChange = {
      change: 'changed',
      kind: 'exact',
      source: '/a',
      before: values,
      after: { ...values, target: 'https://t.test/b', status: 302 },
    }
    expect(changedFields(change)).toEqual([
      { field: 'target', before: 't.test/a', after: 't.test/b' },
      { field: 'status', before: '301', after: '302' },
    ])
  })

  it('shows a removed prefix rule by its base and old target', () => {
    const change: RuleChange = { change: 'removed', kind: 'prefix', source: '/blog/*', before: values, after: null }
    expect(changeLine(change)).toEqual({ source: '/blog/', target: 't.test/a' })
  })

  it('knows when an import changes nothing', () => {
    const result: ReplaceResult = {
      dry_run: true,
      added: 0,
      changed: 0,
      removed: 0,
      unchanged: 4,
      default_changed: false,
      changes: [],
      changes_truncated: false,
      errors: [],
    }
    expect(changesNothing(result)).toBe(true)
    expect(changesNothing({ ...result, default_changed: true })).toBe(false)
  })
})
