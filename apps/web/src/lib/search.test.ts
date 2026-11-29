import { describe, expect, it } from 'vitest'

import { byRank, rankOf } from './search'

describe('rankOf', () => {
  it('ranks a title start over a word start over a match inside, then the detail', () => {
    expect(rankOf('schlaf', 'schlafteq.ch')).toBe(0)
    expect(rankOf('schlaf', 'www.schlafteq.ch')).toBe(1)
    expect(rankOf('schlaf', '/topschlaf')).toBe(2)
    expect(rankOf('schlaf', 'Kunden', 'schlafteq.ch')).toBe(3)
    expect(rankOf('schlaf', 'motormobil.at', 'Motormobil')).toBeNull()
  })

  it('matches everything for an empty query, ignoring case', () => {
    expect(rankOf('', 'Anything')).toBe(0)
    expect(rankOf('schlaf', 'Schlafteq')).toBe(0)
  })
})

describe('byRank', () => {
  it('orders by rank, then kind, then title', () => {
    const hits = [
      { rank: 1, kind: 'domain', title: 'a' },
      { rank: 0, kind: 'rule', title: 'b' },
      { rank: 0, kind: 'domain', title: 'z' },
      { rank: 0, kind: 'domain', title: 'c' },
    ] as const
    expect(hits.toSorted(byRank).map(({ kind, title }) => `${kind}:${title}`)).toEqual([
      'domain:c',
      'domain:z',
      'rule:b',
      'domain:a',
    ])
  })
})
