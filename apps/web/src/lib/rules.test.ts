import { describe, expect, it } from 'vitest'

import type { TestResult } from '@/generated'

import { ruleSentence, type Segment, testReason } from './rules'

const read = (segments: Segment[]) => segments.map(({ text, code }) => (code ? `[${text}]` : text)).join('')

describe('ruleSentence', () => {
  it('reads an exact rule as a sentence, with the paths as code', () => {
    const rule = { kind: 'exact', source: '/wien', target: 'https://example.com/standorte/wien', keep_query: false } as const
    expect(read(ruleSentence(rule))).toBe('When someone opens [/wien], send them to [example.com/standorte/wien]')
  })

  it('says a prefix rule with a /* target keeps the rest of the link', () => {
    const rule = { kind: 'prefix', source: '/blog/*', target: 'https://example.com/news/*', keep_query: false } as const
    expect(read(ruleSentence(rule))).toBe(
      'When a link starts with [/blog/], send it to [example.com/news/] and keep the rest of the link'
    )
    expect(read(ruleSentence({ ...rule, target: 'https://example.com/news' }))).toBe(
      'When a link starts with [/blog/], send it to [example.com/news]'
    )
  })

  it('names patterns and kept queries, and keeps http:// visible', () => {
    const rule = { kind: 'regex', source: '^/p/(\\d+)$', target: 'http://example.com/?id=$1', keep_query: true } as const
    expect(read(ruleSentence(rule))).toBe(
      'When a link matches [^/p/(\\d+)$], send it to [http://example.com/?id=$1], with the query'
    )
  })
})

describe('testReason', () => {
  const result = (over: Partial<TestResult>): TestResult => ({
    normalized_path: '/wien',
    matched: 'exact',
    rule_id: 'r1',
    status: 301,
    location: 'https://example.com/wien',
    ...over,
  })

  it('names the rule and says the query was left off', () => {
    expect(read(testReason(result({}), { source: '/wien' }, 'example.ch/wien?utm_source=x'))).toBe(
      'Permanently, by the rule for [/wien]. The query [?utm_source=x] is left off.'
    )
  })

  it('explains a default answer for now, with the query kept', () => {
    const answer = result({ matched: 'default', rule_id: null, status: 302, location: 'https://example.com/?a=1' })
    expect(read(testReason(answer, undefined, '/nothing?a=1'))).toBe(
      'For now, by the default: no rule matches [/wien]. The query [?a=1] is kept.'
    )
  })
})
