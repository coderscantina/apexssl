import lucideSet from '@iconify-json/lucide/icons.json'

/** The full Lucide set, bundled: a prototype has no reason to subset it. */
export const lucide = lucideSet

/** A Lucide icon by its prefixed name, checked against the set at compile time. */
export type IconName = `lucide:${keyof typeof lucideSet.icons}`
