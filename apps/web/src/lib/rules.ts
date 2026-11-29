import type { Rule, RuleKind, TestResult } from '@/generated'
import { type MessageKey, useI18n } from '@/plugins/i18n'

import { type Segment, withCode } from './sentence'

export type { Segment } from './sentence'

const { t } = useI18n()

/** A URL without `https://`, which every target has; `http://` stays, since it is worth noticing. */
export const shortUrl = (url: string): string => url.replace(/^https:\/\//, '')

/** A prefix source as people read it: `/blog/*` is "/blog/". */
export const prefixBase = (source: string): string => source.replace(/\*$/, '')

/** The filter names of docs/design.md: Single links, Whole sections, Patterns. */
export const kindLabels: Record<RuleKind, MessageKey> = {
  exact: 'rules.kinds.exact',
  prefix: 'rules.kinds.prefix',
  regex: 'rules.kinds.regex',
}

/** "When someone opens /x, send them to y", in runs. */
export function ruleSentence(rule: Pick<Rule, 'kind' | 'source' | 'target' | 'keep_query'>): Segment[] {
  const keepsRest = rule.kind === 'prefix' && rule.target.endsWith('/*')
  const target = shortUrl(keepsRest ? rule.target.slice(0, -1) : rule.target)
  const source = rule.kind === 'prefix' ? prefixBase(rule.source) : rule.source
  const key: MessageKey =
    rule.kind === 'exact'
      ? 'rules.sentence.exact'
      : rule.kind === 'regex'
        ? 'rules.sentence.regex'
        : keepsRest
          ? 'rules.sentence.prefixRest'
          : 'rules.sentence.prefix'
  const sentence = withCode(key, { source, target })
  return rule.keep_query ? [...sentence, { text: t('rules.sentence.keepQuery'), code: false }] : sentence
}

const permanent = (status: number) => status === 301 || status === 308

/** The query of a tested link, without `?`: empty when it has none. */
const queryOf = (input: string): string => {
  const at = input.indexOf('?')
  return at === -1 ? '' : input.slice(at + 1).split('#')[0] ?? ''
}

/**
 * Why the tester's link goes where it goes: how (permanently or for now), by which rule, and
 * what happened to its query. `rule` is the rule the answer names, when the list holds it.
 */
export function testReason(result: TestResult, rule: Pick<Rule, 'source'> | undefined, input: string): Segment[] {
  const how = t(permanent(result.status) ? 'rules.tester.permanently' : 'rules.tester.forNow')
  const by: Segment[] =
    result.matched === 'default'
      ? withCode('rules.tester.byDefault', { path: result.normalized_path }, { how })
      : rule
        ? withCode(
            `rules.tester.by.${result.matched}`,
            { source: result.matched === 'prefix' ? prefixBase(rule.source) : rule.source },
            { how }
          )
        : [{ text: t('rules.tester.byRule', { how }), code: false }]
  const query = queryOf(input)
  if (!query) return by
  const kept = result.location.includes(query)
  return [
    ...by,
    { text: ' ', code: false },
    ...withCode(kept ? 'rules.tester.queryKept' : 'rules.tester.queryDropped', { query: `?${query}` }),
  ]
}
