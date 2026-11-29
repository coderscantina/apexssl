import { type QueryClient, queryOptions, useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'

import { ApiError } from '@/api'
import { identity } from '@/api/identity'
import type { Account, Me } from '@/generated'

export const sessionKey = ['session'] as const

/** Who is signed in, or null. A 401 is an answer here, not an error. */
async function loadSession(): Promise<Me | null> {
  try {
    return await identity.me()
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) return null
    throw error
  }
}

/** Fetched once per page load. Sign-in, sign-out and a 401 anywhere replace it. */
export const sessionQuery = queryOptions({
  queryKey: sessionKey,
  queryFn: loadSession,
  staleTime: Number.POSITIVE_INFINITY,
})

/**
 * Drops everything cached for the account that left and marks the session gone. The session
 * query itself stays, so whatever watches it sees the change.
 */
export function forgetSession(queryClient: QueryClient): void {
  queryClient.removeQueries({ predicate: ({ queryKey }) => queryKey[0] !== sessionKey[0] })
  queryClient.setQueryData(sessionKey, null)
}

/** The signed-in account, with the two transitions that change it. */
export function useSession() {
  const queryClient = useQueryClient()
  const query = useQuery(sessionQuery)
  const user = computed<Account | null>(() => query.data.value?.user ?? null)

  const signOut = useMutation({
    mutationFn: identity.signOut,
    onSettled: () => forgetSession(queryClient),
  })

  return {
    user,
    isAdmin: computed(() => user.value?.is_admin ?? false),
    isLoading: query.isLoading,
    /**
     * After a ceremony's `finish`: the answer is the new session, so nothing is refetched. The
     * cache holds nothing of another account, since signing out clears it.
     */
    signedIn(me: Me) {
      queryClient.setQueryData(sessionKey, me)
    },
    signOut,
  }
}
