import { createSharedComposable } from '@vueuse/core'
import { ref, watchEffect } from 'vue'

export const themes = ['system', 'light', 'dark'] as const
export const accents = ['fuchsia', 'mint'] as const

export type Theme = (typeof themes)[number]
export type Accent = (typeof accents)[number]

/** Shared with the inline script in index.html, which applies both before first paint. */
const THEME_KEY = 'apexssl:theme'
const ACCENT_KEY = 'apexssl:accent'

function stored<T extends string>(key: string, allowed: readonly T[], fallback: T): T {
  try {
    const value = localStorage.getItem(key)
    return allowed.find((option) => option === value) ?? fallback
  } catch {
    return fallback
  }
}

function remember(key: string, value: string): void {
  try {
    localStorage.setItem(key, value)
  } catch {
    // The choice still applies for this session.
  }
}

/**
 * Theme and accent as attributes on <html>, which `assets/css/tokens.css` reads. `system` removes
 * `data-theme`, so the stylesheet follows the system without a script.
 */
export const useAppearance = createSharedComposable(() => {
  const theme = ref<Theme>(stored(THEME_KEY, themes, 'system'))
  const accent = ref<Accent>(stored(ACCENT_KEY, accents, 'fuchsia'))

  watchEffect(() => {
    const { dataset } = document.documentElement
    if (theme.value === 'system') delete dataset.theme
    else dataset.theme = theme.value
    dataset.accent = accent.value
  })

  return {
    theme,
    accent,
    setTheme(next: Theme) {
      theme.value = next
      remember(THEME_KEY, next)
    },
    setAccent(next: Accent) {
      accent.value = next
      remember(ACCENT_KEY, next)
    },
  }
})
