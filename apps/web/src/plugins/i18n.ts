import { createI18n } from 'vue-i18n'

import en from '@/i18n/en.json'

/** Dot-separated paths to the string leaves of a message tree. */
type Paths<T> = {
  [K in keyof T & string]: T[K] extends string ? K : `${K}.${Paths<T[K]>}`
}[keyof T & string]

/** Every key `en.json` defines, e.g. `'nav.home'`. */
export type MessageKey = Paths<typeof en>

export const i18n = createI18n({
  legacy: false,
  locale: 'en',
  messages: { en },
})

/** A literal key has to exist in `en.json`, so a missing message is a type error. */
const t = (key: MessageKey, named?: Record<string, unknown>): string =>
  named ? i18n.global.t(key, named) : i18n.global.t(key)

export const useI18n = () => ({ t })
