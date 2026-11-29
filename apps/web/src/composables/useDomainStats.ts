import { useQuery } from '@tanstack/vue-query'
import type { MaybeRefOrGetter } from 'vue'

import { domains } from '@/api/redirects'

export type { UnmatchedPath } from '@/generated'

/** The links that got the default answer in the last 30 days, busiest first (first page). */
export function useDomainStats(domainId: MaybeRefOrGetter<string>) {
  const query = useQuery({
    queryKey: computed(() => ['domains', 'unmatched', toValue(domainId)]),
    queryFn: () => domains.unmatched(toValue(domainId)),
  })
  return { unmatched: computed(() => query.data.value?.items ?? []) }
}
