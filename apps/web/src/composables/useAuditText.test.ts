import { describe, expect, it } from 'vitest'

import type { AuditEntry } from '@/generated'

import { byDay, useAuditText } from './useAuditText'

const entry = (over: Partial<AuditEntry>): AuditEntry => ({
  id: 'e1',
  at: Date.UTC(2026, 10, 29, 12),
  actor: { kind: 'user', id: 'u1', name: 'Mike' },
  action: 'domain.add',
  target: { kind: 'domain', id: 'd1', label: 'schlafteq.ch' },
  before: null,
  after: null,
  ...over,
})

describe('useAuditText', () => {
  const { actor, what, changes } = useAuditText()

  it('names people, host commands and ApexSSL itself', () => {
    expect(actor(entry({}))).toBe('Mike')
    expect(actor(entry({ actor: { kind: 'cli', id: null, name: 'root' } }))).toBe('Host command')
    expect(actor(entry({ actor: { kind: 'system', id: null, name: '' } }))).toBe('ApexSSL')
  })

  it('writes each action as a sentence, and unknown ones by their name', () => {
    expect(what(entry({}))).toBe('added schlafteq.ch')
    expect(what(entry({ action: 'domain.launch' }))).toBe('did domain.launch on schlafteq.ch')
    expect(what(entry({ action: 'invite.create', after: { role: 'admin', email: 'a@example.com' } }))).toBe(
      'created an admin invite for a@example.com'
    )
  })

  it('lists the fields an update changed, by their label, and none for a create', () => {
    const update = entry({
      action: 'settings.update',
      target: { kind: 'settings', id: null, label: 'Instance' },
      before: { public_ipv4: '203.0.113.7', public_ipv6: null, theme: 'dark' },
      after: { public_ipv4: '203.0.113.7', public_ipv6: '2001:db8::24', theme: 'dark' },
    })
    expect(changes(update)).toEqual([{ field: 'Public IPv6', before: 'None', after: '2001:db8::24' }])
    expect(changes(entry({ after: { name: 'schlafteq.ch' } }))).toEqual([])
  })

  it('leaves out a field that only repeats the target', () => {
    const rename = entry({
      action: 'project.update',
      target: { kind: 'project', id: 'p1', label: 'Motormobil' },
      before: { name: 'Motormobil' },
      after: { name: 'Motormobil' },
    })
    expect(changes(rename)).toEqual([])
  })
})

describe('byDay', () => {
  it('starts a new group wherever the local day changes', () => {
    const noon = new Date(2026, 10, 29, 12).getTime()
    const groups = byDay([
      entry({ id: 'a', at: noon }),
      entry({ id: 'b', at: noon - 3600_000 }),
      entry({ id: 'c', at: noon - 86_400_000 }),
    ])
    expect(groups.map((group) => group.entries.map(({ id }) => id))).toEqual([['a', 'b'], ['c']])
    expect(groups[0]?.label).toBe('Sunday, November 29, 2026')
  })
})
