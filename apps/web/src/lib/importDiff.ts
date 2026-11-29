import type { FieldProblem, ReplaceResult, RuleChange, RuleValues } from '@/generated'

import { prefixBase, shortUrl } from './rules'

/**
 * Where a dry run's problem sits in the file: `rules[3].target` is line 5 (the header is line
 * 1, data rows count from 0), column `target`. A field without a row names the whole file.
 */
export function problemPlace(problem: Pick<FieldProblem, 'field'>): { line: number | null; column: string } {
  const match = /^rules\[(\d+)\]\.(.+)$/.exec(problem.field)
  if (!match) return { line: null, column: problem.field }
  return { line: Number(match[1]) + 2, column: match[2] ?? '' }
}

/** The values of a change that differ, as before and after: what a "changed" line shows. */
export function changedFields(change: Pick<RuleChange, 'before' | 'after'>): {
  field: keyof RuleValues
  before: string
  after: string
}[] {
  const { before, after } = change
  if (!before || !after) return []
  const fields = ['target', 'status', 'keep_query', 'enabled'] as const
  const show = (value: RuleValues[keyof RuleValues]) => (typeof value === 'string' ? shortUrl(value) : String(value))
  return fields
    .filter((field) => before[field] !== after[field])
    .map((field) => ({ field, before: show(before[field]), after: show(after[field]) }))
}

/** A change's source as people read it, and where it sends links after (or before) the import. */
export function changeLine(change: RuleChange): { source: string; target: string } {
  const values = change.after ?? change.before
  return {
    source: change.kind === 'prefix' ? prefixBase(change.source) : change.source,
    target: values ? shortUrl(values.target) : '',
  }
}

/** Nothing would change: the import button has nothing to do. */
export const changesNothing = (result: ReplaceResult): boolean =>
  result.added + result.changed + result.removed === 0 && !result.default_changed
