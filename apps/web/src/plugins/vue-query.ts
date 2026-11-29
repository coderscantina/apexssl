import { MutationCache, QueryCache, QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import type { App } from 'vue'

import { ApiError } from '@/api/client'
import { forgetSession } from '@/composables/useSession'

/** A 401 from any call means the session ended elsewhere: forget it, and the app sends the person to sign-in. */
function endSessionOn401(error: Error): void {
  if (error instanceof ApiError && error.status === 401) forgetSession(queryClient)
}

export const queryClient = new QueryClient({
  queryCache: new QueryCache({ onError: endSessionOn401 }),
  mutationCache: new MutationCache({ onError: endSessionOn401 }),
  defaultOptions: {
    queries: {
      refetchOnWindowFocus: false,
      // A refusal (4xx) is final. Only transport and server trouble is retried.
      retry: (failureCount, error) => !(error instanceof ApiError && error.status < 500) && failureCount < 2,
      staleTime: 1000 * 60 * 5,
      gcTime: 1000 * 60 * 30,
    },
  },
})

export function installVueQuery(app: App): void {
  app.use(VueQueryPlugin, { queryClient })
}
