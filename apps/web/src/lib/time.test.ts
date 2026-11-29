import { expect, it } from 'vitest'

import { lastDays } from './time'

it('counts the last days in UTC with both ends included', () => {
  const now = Date.UTC(2026, 10, 29, 23, 30)
  expect(lastDays(1, now)).toEqual({ from: '2026-11-29', to: '2026-11-29' })
  expect(lastDays(7, now)).toEqual({ from: '2026-11-23', to: '2026-11-29' })
  expect(lastDays(30, Date.UTC(2026, 2, 1, 0, 5))).toEqual({ from: '2026-01-31', to: '2026-03-01' })
})
