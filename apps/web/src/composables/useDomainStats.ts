import type { MaybeRefOrGetter } from 'vue'

/**
 * A path that got the default answer, from `GET /api/v1/domains/{id}/unmatched`
 * (docs/contracts/api.md, "Stats and unmatched paths"). Written here until the stats types are
 * generated; then this is the generated `UnmatchedPath`.
 */
export interface UnmatchedPath {
  path: string
  hits: number
  last_day: string
}

/**
 * The stats a domain's screens show beyond what the domain list carries: the links that had no
 * rule in the last 30 days, busiest first.
 *
 * The stats routes are not merged yet, so this answers an empty list. To wire it, add
 * `unmatched` to `src/api/redirects.ts` and return a `useQuery` on it here, keyed under
 * `['domains', 'unmatched', id]`, with the same shape.
 */
export function useDomainStats(domainId: MaybeRefOrGetter<string>) {
  void domainId
  return {
    unmatched: computed<UnmatchedPath[]>(() => []),
  }
}
