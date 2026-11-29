import type { RouteLocationNormalized, RouteLocationRaw } from 'vue-router'

import type { Account } from '@/generated'

/** Who may open a route. `signed-in` is the default. */
export type Access = 'signed-in' | 'signed-out' | 'anyone' | 'admin'

/** A path inside the app, never another origin: `/x` but not `//evil.test` or `https://…`. */
export const isLocalPath = (value: unknown): value is string =>
  typeof value === 'string' && value.startsWith('/') && !value.startsWith('//') && !value.startsWith('/\\')

/**
 * Where a navigation goes, given who is signed in. Signed-out visitors land on sign-in and come
 * back to where they were headed; signed-in people skip sign-in; admin pages send others home.
 */
export function guard(
  to: Pick<RouteLocationNormalized, 'fullPath' | 'query' | 'meta'>,
  user: Pick<Account, 'is_admin'> | null
): true | RouteLocationRaw {
  const access = to.meta.access ?? 'signed-in'
  if (access === 'anyone') return true
  if (access === 'signed-out') {
    if (!user) return true
    return isLocalPath(to.query.next) ? to.query.next : { name: 'home' }
  }
  if (!user) return { name: 'sign-in', query: to.fullPath === '/' ? {} : { next: to.fullPath } }
  if (access === 'admin' && !user.is_admin) return { name: 'home' }
  return true
}
