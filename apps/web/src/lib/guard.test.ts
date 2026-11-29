import { describe, expect, it } from 'vitest'
import type { RouteMeta } from 'vue-router'

import { guard } from './guard'

const to = (fullPath: string, meta: RouteMeta = {}, query: Record<string, string> = {}) => ({ fullPath, meta, query })
const member = { is_admin: false }
const admin = { is_admin: true }

describe('guard', () => {
  it('sends signed-out visitors to sign-in and remembers where they were going', () => {
    expect(guard(to('/members?x=1'), null)).toEqual({ name: 'sign-in', query: { next: '/members?x=1' } })
    expect(guard(to('/'), null)).toEqual({ name: 'sign-in', query: {} })
  })

  it('lets signed-in people through', () => {
    expect(guard(to('/members'), member)).toBe(true)
  })

  it('sends signed-in people away from sign-in, to a local next path only', () => {
    const signIn = { access: 'signed-out' } as const
    expect(guard(to('/sign-in', signIn), null)).toBe(true)
    expect(guard(to('/sign-in', signIn, { next: '/members' }), member)).toBe('/members')
    expect(guard(to('/sign-in', signIn, { next: '//evil.test' }), member)).toEqual({ name: 'home' })
    expect(guard(to('/sign-in', signIn, { next: 'https://evil.test' }), member)).toEqual({ name: 'home' })
  })

  it('keeps admin pages to admins', () => {
    const adminOnly = { access: 'admin' } as const
    expect(guard(to('/settings/users', adminOnly), member)).toEqual({ name: 'home' })
    expect(guard(to('/settings/users', adminOnly), admin)).toBe(true)
    expect(guard(to('/settings/users', adminOnly), null)).toEqual({
      name: 'sign-in',
      query: { next: '/settings/users' },
    })
  })

  it('opens link pages to anyone', () => {
    expect(guard(to('/invite', { access: 'anyone' }), null)).toBe(true)
    expect(guard(to('/invite', { access: 'anyone' }), member)).toBe(true)
  })
})
