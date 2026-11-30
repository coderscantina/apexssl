import { describe, expect, it } from 'vitest'

import { atLeast, roles } from './roles'

describe('atLeast', () => {
  it('ranks a manager between editor and owner', () => {
    expect(roles).toEqual(['viewer', 'editor', 'manager', 'owner'])
    expect(atLeast('manager', 'editor')).toBe(true)
    expect(atLeast('manager', 'manager')).toBe(true)
    expect(atLeast('manager', 'owner')).toBe(false)
    expect(atLeast(null, 'viewer')).toBe(false)
  })
})
