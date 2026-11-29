// @vitest-environment happy-dom
import { expect, it } from 'vitest'
import { nextTick } from 'vue'

import { useAppearance } from './useAppearance'

it('switches the theme and accent attributes on <html>', async () => {
  const { dataset } = document.documentElement
  const { setTheme, setAccent } = useAppearance()
  expect({ ...dataset }).toEqual({ accent: 'fuchsia' })

  setTheme('light')
  setAccent('mint')
  await nextTick()
  expect({ ...dataset }).toEqual({ theme: 'light', accent: 'mint' })

  setTheme('system')
  setAccent('fuchsia')
  await nextTick()
  expect({ ...dataset }).toEqual({ accent: 'fuchsia' })
})
