import type { DnsRecord, DomainCertificate, DomainState, DomainSummary } from '@/generated'
import type { MessageKey } from '@/plugins/i18n'

/**
 * How a domain is doing, in the words of docs/design.md. `setup` is a step the owner still has
 * to take (fuchsia), `problem` something that broke (amber), `quiet` a working domain.
 */
export type DomainStatus =
  | { word: 'working'; tone: 'quiet' }
  | { word: 'needsDns' | 'gettingCertificate'; tone: 'setup' }
  | { word: 'wrongServer' | 'certificateFailed'; tone: 'problem' }

export function domainStatus({ state, dns_ok }: Pick<DomainSummary, 'state' | 'dns_ok'>): DomainStatus {
  const byState: Record<DomainState, DomainStatus> = {
    pending_dns: { word: 'needsDns', tone: 'setup' },
    misconfigured: { word: 'wrongServer', tone: 'problem' },
    issuing: { word: 'gettingCertificate', tone: 'setup' },
    cert_failed: { word: 'certificateFailed', tone: 'problem' },
    active: dns_ok ? { word: 'working', tone: 'quiet' } : { word: 'wrongServer', tone: 'problem' },
  }
  return byState[state]
}

/** Whether the owner has something to do: every state but working, and a certificate on its way. */
export const needsYou = (domain: Pick<DomainSummary, 'state' | 'dns_ok'>): boolean => {
  const { word } = domainStatus(domain)
  return word !== 'working' && word !== 'gettingCertificate'
}

/** Polls a domain while the lifecycle worker may change it: anything short of working. */
export const settling = (domain: Pick<DomainSummary, 'state' | 'dns_ok'>): boolean =>
  domainStatus(domain).word !== 'working'

/** The record's name the way DNS hosts ask for it: `@` for the apex, `www` below it. */
export function relativeName(record: Pick<DnsRecord, 'name'>, domain: string): string {
  if (record.name === domain) return '@'
  const suffix = `.${domain}`
  return record.name.endsWith(suffix) ? record.name.slice(0, -suffix.length) : record.name
}

/** What the owner does about one record: nothing, add it, change it, or remove it. */
export type RecordAction = 'done' | 'add' | 'change' | 'remove'

export function recordAction(record: Pick<DnsRecord, 'status' | 'expected'>): RecordAction {
  if (record.status === 'ok') return 'done'
  if (record.status === 'missing') return 'add'
  return record.expected.length === 0 ? 'remove' : 'change'
}

/**
 * The records the owner has to look at, in the order a person works through them: missing, then
 * wrong. An AAAA record that must not exist and doesn't is not a record to set, so it is left out.
 */
export function recordsToShow(records: DnsRecord[]): { open: DnsRecord[]; done: DnsRecord[] } {
  const relevant = records.filter((record) => record.expected.length > 0 || record.found.length > 0)
  const rank: Record<RecordAction, number> = { add: 0, change: 1, remove: 2, done: 3 }
  const open = relevant
    .filter((record) => recordAction(record) !== 'done')
    .toSorted((a, b) => rank[recordAction(a)] - rank[recordAction(b)])
  return { open, done: relevant.filter((record) => recordAction(record) === 'done') }
}

/**
 * The instance has no public IPv4 yet, so no A record can be named and no check can pass. A
 * record already pointing somewhere reads as unexpected then, and still waits for the address.
 */
export const missingAddress = (records: DnsRecord[]): boolean =>
  records.some((record) => record.type === 'A' && record.expected.length === 0)

/**
 * The sentence that explains a failed certificate: the reason Caddy logged when there is one,
 * otherwise what ApexSSL's own check found.
 */
export function certFailureKey({ error, issuance_error }: Pick<DomainCertificate, 'error' | 'issuance_error'>): MessageKey {
  if (issuance_error) return `domain.issuanceReasons.${issuance_error.reason}`
  return `domain.certErrors.${error ?? 'unknown'}`
}
