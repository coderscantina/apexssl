import type {
  Domain,
  DomainCreate,
  DomainOrTransfer,
  DomainStats,
  DomainState,
  DomainSummary,
  DomainUpdate,
  Page,
  ReplaceResult,
  Rule,
  RuleInput,
  RuleKind,
  RulePatch,
  RuleStats,
  Settings,
  SettingsUpdate,
  TestResult,
  Transfer,
  UnmatchedPath,
} from '@/generated'

import { api } from './index'

export interface DomainFilter {
  q?: string
  state?: DomainState
}

/** Every page of a paged list, for lists the screen shows whole (a domain's rules, its domains). */
async function all<T>(load: (cursor: string | undefined) => Promise<Page<T>>): Promise<T[]> {
  const items: T[] = []
  let cursor: string | undefined
  do {
    const page = await load(cursor)
    items.push(...page.items)
    cursor = page.next_cursor ?? undefined
  } while (cursor)
  return items
}

/** Domains, their DNS checks and transfers, and the URL tester. */
export const domains = {
  /** The domains of one project, or of every project the caller sees with `projectId` null. */
  list: (projectId: string | null, filter: DomainFilter = {}) =>
    all((cursor) =>
      api.request<Page<DomainSummary>>('GET', projectId ? `/projects/${projectId}/domains` : '/domains', {
        query: { ...filter, cursor, limit: 1000 },
      })
    ),
  get: (id: string) => api.request<Domain>('GET', `/domains/${id}`),
  create: (projectId: string, body: DomainCreate) =>
    api.request<DomainOrTransfer>('POST', `/projects/${projectId}/domains`, { body }),
  update: (id: string, body: DomainUpdate) => api.request<Domain>('PATCH', `/domains/${id}`, { body }),
  remove: (id: string) => api.request<void>('DELETE', `/domains/${id}`),
  check: (id: string) => api.request<Domain>('POST', `/domains/${id}/check`),
  test: (id: string, url: string, signal?: AbortSignal) =>
    api.request<TestResult>('POST', `/domains/${id}/test`, { body: { url }, signal }),

  unmatched: (id: string, range: DayRange = {}, limit?: number) =>
    api.request<Page<UnmatchedPath>>('GET', `/domains/${id}/unmatched`, { query: { ...range, limit } }),
  stats: (id: string, range: DayRange) => api.request<DomainStats>('GET', `/domains/${id}/stats`, { query: { ...range } }),
  /** Admins only: the domain changes project at once, with its rules and counters. */
  move: (id: string, projectId: string) =>
    api.request<Domain>('POST', `/domains/${id}/move`, { body: { project_id: projectId } }),
  transfers: (projectId: string) => api.request<Page<Transfer>>('GET', `/projects/${projectId}/transfers`),
  checkTransfer: (projectId: string, id: string) =>
    api.request<DomainOrTransfer>('POST', `/projects/${projectId}/transfers/${id}/check`),
  cancelTransfer: (projectId: string, id: string) =>
    api.request<void>('DELETE', `/projects/${projectId}/transfers/${id}`),
}

/** Days as `YYYY-MM-DD` in UTC, both included. The API's default is the last 30 days. */
export interface DayRange {
  from?: string
  to?: string
}

export interface RuleFilter extends DayRange {
  kind?: RuleKind
  q?: string
  sort?: 'order' | 'hits'
}

/** The rules of one domain. */
export const rules = {
  list: (domainId: string, filter: RuleFilter = {}) =>
    all((cursor) =>
      api.request<Page<Rule>>('GET', `/domains/${domainId}/rules`, { query: { ...filter, cursor, limit: 1000 } })
    ),
  /** One page only, for a short list such as the busiest rules or search hits. */
  top: (domainId: string, filter: RuleFilter, limit: number) =>
    api.request<Page<Rule>>('GET', `/domains/${domainId}/rules`, { query: { ...filter, limit } }),
  stats: (domainId: string, id: string, range: DayRange) =>
    api.request<RuleStats>('GET', `/domains/${domainId}/rules/${id}/stats`, { query: { ...range } }),
  create: (domainId: string, body: RuleInput) => api.request<Rule>('POST', `/domains/${domainId}/rules`, { body }),
  update: (domainId: string, id: string, body: RulePatch) =>
    api.request<Rule>('PATCH', `/domains/${domainId}/rules/${id}`, { body }),
  remove: (domainId: string, id: string) => api.request<void>('DELETE', `/domains/${domainId}/rules/${id}`),
  order: (domainId: string, ruleIds: string[]) =>
    api.request<void>('PUT', `/domains/${domainId}/rules/order`, { body: { rule_ids: ruleIds } }),
  /** Replaces every rule with a CSV file's, or with `dryRun` only says what that would change. */
  importCsv: (domainId: string, csv: string, dryRun: boolean) =>
    api.request<ReplaceResult>('PUT', `/domains/${domainId}/rules`, {
      query: { dry_run: dryRun },
      raw: { type: 'text/csv', data: csv },
    }),
  /** A same-origin download link: the browser sends the session cookie with it. */
  exportUrl: (domainId: string) => `/api/v1/domains/${domainId}/rules.csv`,
}

/** The instance's public addresses, which every domain's A and AAAA records point at. */
export const instance = {
  settings: () => api.request<Settings>('GET', '/admin/settings'),
  update: (body: SettingsUpdate) =>
    api.request<Settings>('PATCH', '/admin/settings', { body }),
}
