import { useQuery } from '@tanstack/vue-query'
import type { MaybeRefOrGetter } from 'vue'

import { domains } from '@/api/redirects'
import type { Role } from '@/generated'
import { settling } from '@/lib/domains'

import { useScope } from './useScope'
import { useSession } from './useSession'

/** Every cached domain list and domain sits under this key, so one invalidation refreshes them all. */
export const domainsKey = ['domains'] as const

/** How often a domain that is still settling is reloaded: loosely the worker's 30 s backoff, a bit eager. */
const POLL_MS = 10_000

/**
 * The domains of the picked project, or of every project for an admin with "All projects".
 * `every` lists every domain the caller sees, whatever is picked.
 */
export function useDomainList({ every = false } = {}) {
  const { project, isLoading: scopeLoading } = useScope()
  const projectId = computed(() => (every ? null : (project.value?.id ?? null)))
  const query = useQuery({
    queryKey: computed(() => [...domainsKey, 'list', projectId.value]),
    queryFn: () => domains.list(projectId.value),
    enabled: computed(() => !scopeLoading.value),
    // A list with a domain still being set up follows it without a reload.
    refetchInterval: (state) => (state.state.data?.some(settling) ? POLL_MS : false),
  })
  return { domains: computed(() => query.data.value ?? []), query, projectId }
}

/** One domain, reloaded every 10 s until it works. */
export function useDomain(id: MaybeRefOrGetter<string>) {
  return useQuery({
    queryKey: computed(() => [...domainsKey, 'one', toValue(id)]),
    queryFn: () => domains.get(toValue(id)),
    refetchInterval: (state) => (state.state.data && settling(state.state.data) ? POLL_MS : false),
  })
}

const rank: Record<Role, number> = { viewer: 0, editor: 1, owner: 2 }

/**
 * The caller's role in a project, from the project list (an admin is owner everywhere), and what
 * it allows: editors change rules and default targets, owners also domains.
 */
export function useRoleIn(projectId: MaybeRefOrGetter<string | null | undefined>) {
  const { projects } = useScope()
  const { isAdmin } = useSession()
  const role = computed<Role | null>(() => {
    if (isAdmin.value) return 'owner'
    const id = toValue(projectId)
    return projects.value.find((project) => project.id === id)?.role ?? null
  })
  const atLeast = (need: Role) => computed(() => role.value !== null && rank[role.value] >= rank[need])
  return { role, canEdit: atLeast('editor'), canOwn: atLeast('owner') }
}
