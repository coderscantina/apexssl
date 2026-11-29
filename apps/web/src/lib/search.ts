export const searchKinds = ['domain', 'rule', 'project', 'member', 'page'] as const
export type SearchKind = (typeof searchKinds)[number]

/** Lower is better: 0 the title starts with the query, 1 a word in it does, 2 it holds it, 3 the detail does. */
export function rankOf(needle: string, title: string, detail = ''): number | null {
  const text = title.toLowerCase()
  if (!needle || text.startsWith(needle)) return 0
  const at = text.indexOf(needle)
  if (at > 0) return /[\s/.\-_@]/.test(text[at - 1] ?? '') ? 1 : 2
  return detail.toLowerCase().includes(needle) ? 3 : null
}

/** Best rank first, then by kind in `searchKinds` order, then by title. */
export function byRank<T extends { rank: number; kind: SearchKind; title: string }>(a: T, b: T): number {
  return a.rank - b.rank || searchKinds.indexOf(a.kind) - searchKinds.indexOf(b.kind) || a.title.localeCompare(b.title)
}
