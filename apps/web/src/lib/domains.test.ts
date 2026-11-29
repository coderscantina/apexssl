import { describe, expect, it } from 'vitest'

import type { DnsRecord } from '@/generated'

import { certFailureKey, domainStatus, missingAddress, needsYou, recordAction, recordsToShow, relativeName } from './domains'

const record = (over: Partial<DnsRecord>): DnsRecord => ({
  name: 'example.com',
  type: 'A',
  expected: ['203.0.113.7'],
  found: [],
  status: 'missing',
  resolvers_agree: true,
  ...over,
})

describe('domainStatus', () => {
  it('words every state, and an active domain whose DNS moved away is a problem', () => {
    expect(domainStatus({ state: 'active', dns_ok: true }).word).toBe('working')
    expect(domainStatus({ state: 'active', dns_ok: false })).toEqual({ word: 'wrongServer', tone: 'problem' })
    expect(domainStatus({ state: 'pending_dns', dns_ok: false })).toEqual({ word: 'needsDns', tone: 'setup' })
    expect(domainStatus({ state: 'cert_failed', dns_ok: true }).tone).toBe('problem')
  })

  it('does not ask the owner to act while the certificate is on its way', () => {
    expect(needsYou({ state: 'issuing', dns_ok: true })).toBe(false)
    expect(needsYou({ state: 'misconfigured', dns_ok: false })).toBe(true)
  })
})

describe('records', () => {
  it('names records relative to the domain', () => {
    expect(relativeName({ name: 'example.com' }, 'example.com')).toBe('@')
    expect(relativeName({ name: 'www.example.com' }, 'example.com')).toBe('www')
    expect(relativeName({ name: '_apexssl.example.com' }, 'example.com')).toBe('_apexssl')
  })

  it('says what to do with each record', () => {
    expect(recordAction(record({}))).toBe('add')
    expect(recordAction(record({ status: 'wrong', found: ['198.51.100.1'] }))).toBe('change')
    expect(recordAction(record({ type: 'AAAA', expected: [], found: ['2001:db8::1'], status: 'unexpected' }))).toBe(
      'remove'
    )
    expect(recordAction(record({ status: 'ok' }))).toBe('done')
  })

  it('leaves out an AAAA record that must not exist and does not, and lists missing records first', () => {
    const wrong = record({ name: 'www.example.com', type: 'CNAME', status: 'wrong', found: ['shop.test'] })
    const missing = record({})
    const absentAaaa = record({ type: 'AAAA', expected: [], status: 'ok' })
    const done = record({ name: 'www.example.com', status: 'ok', found: ['203.0.113.7'] })
    expect(recordsToShow([wrong, absentAaaa, missing, done])).toEqual({ open: [missing, wrong], done: [done] })
  })
})

describe('certFailureKey', () => {
  it('prefers the reason Caddy logged over what the check found', () => {
    const issuance_error = { reason: 'caa', message: 'HTTP 403 urn:ietf:params:acme:error:caa - CAA', failed_at: 0 } as const
    expect(certFailureKey({ error: 'handshake_timeout', issuance_error })).toBe('domain.issuanceReasons.caa')
    expect(certFailureKey({ error: 'handshake_timeout', issuance_error: null })).toBe('domain.certErrors.handshake_timeout')
    expect(certFailureKey({ error: null, issuance_error: null })).toBe('domain.certErrors.unknown')
  })
})

describe('missingAddress', () => {
  it('asks for the address while none is set, even when an A record already exists', () => {
    expect(missingAddress([record({ expected: [] })])).toBe(true)
    expect(missingAddress([record({ expected: [], found: ['78.232.48.149'], status: 'unexpected' })])).toBe(true)
    expect(missingAddress([record({})])).toBe(false)
  })
})
