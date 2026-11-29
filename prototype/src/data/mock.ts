/** Mock data for the prototype. Names are real customers, numbers are made up but plausible. */

export type DomainStatus = 'active' | 'pending-dns' | 'invalid' | 'issuing'
export type StatusCode = 301 | 302 | 307 | 308
export type RuleKind = 'exact' | 'prefix' | 'regex'
export type Role = 'owner' | 'editor' | 'viewer'
export type RecordState = 'found' | 'waiting' | 'wrong'

export interface DnsRecord {
  type: 'A' | 'AAAA' | 'CNAME' | 'TXT'
  name: string
  value: string
  state: RecordState
  /** What the resolver returned when it is not what we asked for. */
  seen?: string
}

export interface Domain {
  name: string
  project: string
  status: DomainStatus
  target: string
  code: StatusCode
  keepPath: boolean
  keepQuery: boolean
  rules: number
  /** Hits per day, oldest first, the last entry is today so far. */
  daily: number[]
  certExpires?: string
  added: string
}

export interface Project {
  id: string
  name: string
  role: Role
}

export interface Rule {
  id: number
  kind: RuleKind
  from: string
  to: string
  code: StatusCode
  keepQuery: boolean
  keepPath: boolean
  hits30: number
}

export interface Member {
  name: string
  email: string
  role: Role
  lastSeen: string
  passkeys: number
  you?: boolean
}

export interface Invite {
  role: Role
  email?: string
  createdBy: string
  expires: string
  link: string
}

export interface AuditEntry {
  who: string
  what: string
  subject: string
  when: string
}

/** Deterministic noise, so every capture draws the same sparkline. */
const seeded = (seed: number) => {
  let s = seed
  return () => {
    s = (s * 16807) % 2147483647
    return (s - 1) / 2147483646
  }
}

/** 30 days of hits around `base`, with quieter weekends and today cut at 14:00. */
const series = (base: number, seed: number, weekendDip = 0.72): number[] => {
  const rnd = seeded(seed)
  return Array.from({ length: 30 }, (_, i) => {
    // 2026-10-31 was a Saturday; index 29 is today, Sunday 2026-11-29.
    const weekday = (i + 6) % 7
    const weekend = weekday === 0 || weekday === 6
    const v = base * (weekend ? weekendDip : 1) * (0.86 + rnd() * 0.28)
    return Math.round(i === 29 ? v * 0.58 : v)
  })
}

export const instance = {
  host: 'redirect.coderscantina.com',
  ipv4: '91.107.218.44',
  ipv6: '2a01:4f8:c012:9a3e::1',
  version: '0.4.0',
}

export const me = { name: 'Mike Wallner', email: 'mike@coderscantina.com', admin: true }

export const projects: Project[] = [
  { id: 'coders-cantina', name: "Coder's Cantina", role: 'owner' },
  { id: 'gesundheitshaus', name: 'Gesundheitshaus', role: 'owner' },
  { id: 'rockhouse', name: 'Rockhouse', role: 'owner' },
  { id: 'schmidt-automobile', name: 'Schmidt Automobile', role: 'editor' },
  { id: 'motormobil', name: 'Motormobil', role: 'owner' },
]

const zeros = Array.from({ length: 30 }, () => 0)

export const domains: Domain[] = [
  { name: 'coderscantina.com', project: 'coders-cantina', status: 'active', target: 'https://www.coderscantina.com', code: 301, keepPath: true, keepQuery: true, rules: 4, daily: series(310, 3), certExpires: '2027-01-14', added: '2026-11-02' },
  { name: 'ravnmail.com', project: 'coders-cantina', status: 'active', target: 'https://www.ravnmail.com', code: 301, keepPath: true, keepQuery: true, rules: 0, daily: series(140, 5), certExpires: '2027-01-19', added: '2026-11-02' },
  { name: 'schlafteq.ch', project: 'gesundheitshaus', status: 'active', target: 'https://schlafteq.com/de-ch', code: 301, keepPath: false, keepQuery: false, rules: 675, daily: series(11400, 7, 0.8), certExpires: '2027-02-03', added: '2026-11-05' },
  { name: 'slaapteq.nl', project: 'gesundheitshaus', status: 'active', target: 'https://slaapteq.com/nl-nl', code: 301, keepPath: false, keepQuery: false, rules: 138, daily: series(1650, 11, 0.78), certExpires: '2027-02-03', added: '2026-11-05' },
  { name: 'schlafteq.at', project: 'gesundheitshaus', status: 'active', target: 'https://schlafteq.com/de-at', code: 301, keepPath: false, keepQuery: false, rules: 0, daily: series(820, 13), certExpires: '2027-02-04', added: '2026-11-06' },
  { name: 'schlafteq.de', project: 'gesundheitshaus', status: 'pending-dns', target: 'https://schlafteq.com/de-de', code: 301, keepPath: false, keepQuery: false, rules: 0, daily: zeros, added: '2026-11-28' },
  { name: 'rockhouse.at', project: 'rockhouse', status: 'invalid', target: 'https://www.rockhouse.at', code: 301, keepPath: true, keepQuery: true, rules: 12, daily: [...series(260, 17).slice(0, 26), 0, 0, 0, 0], certExpires: '2027-01-21', added: '2026-11-03' },
  { name: 'schmidtauto.at', project: 'schmidt-automobile', status: 'active', target: 'https://www.schmidtauto.at', code: 301, keepPath: true, keepQuery: true, rules: 9, daily: series(280, 19), certExpires: '2027-01-27', added: '2026-11-04' },
  { name: 'fahrzeuge.motormobil.at', project: 'motormobil', status: 'active', target: 'https://www.motormobil.at/de/fahrzeug-finden/lagernde-fahrzeuge/', code: 302, keepPath: false, keepQuery: true, rules: 0, daily: series(640, 23, 0.6), certExpires: '2027-01-30', added: '2026-11-04' },
]

export const domain = (name: string): Domain => {
  const found = domains.find((d) => d.name === name)
  if (!found) throw new Error(`unknown domain ${name}`)
  return found
}

export const project = (id: string): Project => {
  const found = projects.find((p) => p.id === id)
  if (!found) throw new Error(`unknown project ${id}`)
  return found
}

export const projectDomains = (id: string): Domain[] => domains.filter((d) => d.project === id)

export const today = (d: Domain): number => d.daily.at(-1) ?? 0
export const sum = (values: number[]): number => values.reduce((a, b) => a + b, 0)

export const statusLabel: Record<DomainStatus, string> = {
  active: 'Active',
  'pending-dns': 'Pending DNS',
  invalid: 'Invalid configuration',
  issuing: 'Issuing certificate',
}

/** Why a domain is not active, in one line. */
export const statusReason: Partial<Record<DomainStatus, string>> = {
  'pending-dns': 'A record found, AAAA and www not set yet',
  invalid: 'A record points to 185.53.177.20, not this server',
  issuing: "Waiting for Let's Encrypt",
}

/** The records schlafteq.de needs, mid-way through onboarding. */
export const onboardingRecords: DnsRecord[] = [
  { type: 'A', name: '@', value: instance.ipv4, state: 'found' },
  { type: 'AAAA', name: '@', value: instance.ipv6, state: 'waiting' },
  { type: 'CNAME', name: 'www', value: instance.host, state: 'wrong', seen: 'schlafteq-de.myshopify.com' },
]

/* Rules for schlafteq.ch: 668 exact paths, 4 prefixes, 3 regex rules. */

const cities = [
  'wien', 'zuerich', 'bern', 'basel', 'luzern', 'st-gallen', 'winterthur', 'lausanne', 'genf', 'lugano', 'chur', 'zug', 'thun',
  'aarau', 'biel', 'schaffhausen', 'fribourg', 'olten', 'baden', 'wil', 'solothurn', 'sion', 'neuchatel', 'rapperswil',
  'frauenfeld', 'kreuzlingen', 'uster', 'dietikon', 'wetzikon', 'emmen', 'kriens', 'bulle', 'yverdon', 'montreux',
  'vevey', 'locarno', 'bellinzona', 'davos', 'arosa', 'interlaken', 'spiez', 'burgdorf', 'langenthal', 'zofingen',
  'wohlen', 'lenzburg', 'brugg', 'wettingen', 'buelach', 'kloten', 'horgen', 'meilen', 'kuesnacht', 'adliswil', 'thalwil',
]

const products = [
  'matratzen/taschenfederkern', 'matratzen/kaltschaum', 'matratzen/latex', 'matratzen/visco', 'kissen/nackenstuetz',
  'kissen/daunen', 'lattenroste/motorisch', 'lattenroste/starr', 'boxspringbetten/oslo', 'boxspringbetten/bergen',
  'duvets/sommer', 'duvets/winter', 'topper/gel', 'topper/visco', 'zubehoer/schoner',
]

/** Hits over 30 days by path family: city pages and the blog are busy, old campaigns quiet. */
const hitsFor = (rnd: () => number, from: string, rank: number): number => {
  const family: [string, number][] = [
    ['/schlafexperte/', 3200], ['/blog/', 4100], ['/filialen/', 900], ['/produkte/', 1400], ['/ratgeber/', 1800],
    ['^/filiale/', 620], ['/beratung/', 380], ['/shop/', 950], ['^/(fr', 540], ['/fr/', 160], ['^/produkt/', 410],
  ]
  const base = family.find(([prefix]) => from.startsWith(prefix))?.[1] ?? 18
  return Math.round((base / Math.sqrt(rank + 1)) * (0.6 + rnd() * 0.8))
}

const buildRules = (): Rule[] => {
  const rnd = seeded(42)
  const exact: Omit<Rule, 'id' | 'hits30'>[] = []
  const push = (from: string, to: string) =>
    exact.push({ kind: 'exact', from, to, code: 301, keepQuery: false, keepPath: false })
  for (const city of cities) push(`/schlafexperte/${city}`, `https://schlafteq.com/de-ch/standorte/${city}`)
  for (const p of products) push(`/produkte/${p}`, `https://schlafteq.com/de-ch/${p}`)
  for (const city of cities) push(`/filialen/${city}`, `https://schlafteq.com/de-ch/standorte/${city}`)
  for (const city of cities) push(`/beratung/${city}`, `https://schlafteq.com/de-ch/standorte/${city}#termin`)
  for (const city of cities) push(`/fr/expert-du-sommeil/${city}`, `https://schlafteq.com/fr-ch/sites/${city}`)
  let n = 1
  while (exact.length < 668) {
    const p = products[n % products.length] ?? 'matratzen'
    push(`/aktion/${2018 + (n % 8)}/${p.replace('/', '-')}-${n}`, `https://schlafteq.com/de-ch/${p}`)
    n++
  }
  const prefixes: Omit<Rule, 'id' | 'hits30'>[] = [
    { kind: 'prefix', from: '/blog/*', to: 'https://schlafteq.com/de-ch/magazin/*', code: 301, keepQuery: true, keepPath: true },
    { kind: 'prefix', from: '/ratgeber/*', to: 'https://schlafteq.com/de-ch/magazin/*', code: 301, keepQuery: true, keepPath: true },
    { kind: 'prefix', from: '/shop/*', to: 'https://schlafteq.com/de-ch/shop/*', code: 301, keepQuery: true, keepPath: true },
    { kind: 'prefix', from: '/schlafexperte/*', to: 'https://schlafteq.com/de-ch/standorte', code: 301, keepQuery: false, keepPath: false },
  ]
  const regex: Omit<Rule, 'id' | 'hits30'>[] = [
    { kind: 'regex', from: '^/filiale/(\\d+)$', to: 'https://schlafteq.com/de-ch/standorte?id=$1', code: 301, keepQuery: false, keepPath: false },
    { kind: 'regex', from: '^/(fr|it)/(.*)$', to: 'https://schlafteq.com/$1-ch/$2', code: 301, keepQuery: true, keepPath: false },
    { kind: 'regex', from: '^/produkt/(\\d+)-.*$', to: 'https://schlafteq.com/de-ch/p/$1', code: 308, keepQuery: true, keepPath: false },
  ]
  const ranks = new Map<string, number>()
  return [...exact, ...prefixes, ...regex].map((r, i) => {
    const family = r.from.split('/').slice(0, 2).join('/')
    const rank = ranks.get(family) ?? 0
    ranks.set(family, rank + 1)
    return { ...r, id: i + 1, hits30: hitsFor(rnd, r.from, rank) }
  })
}

export const rules: Rule[] = buildRules()

/** Busiest first, the order the grid and the stats sort by. */
export const rulesByHits = [...rules].sort((a, b) => b.hits30 - a.hits30)

export const ruleCounts = {
  exact: rules.filter((r) => r.kind === 'exact').length,
  prefix: rules.filter((r) => r.kind === 'prefix').length,
  regex: rules.filter((r) => r.kind === 'regex').length,
}

export const unmatched: { path: string; hits: number; lastSeen: string }[] = [
  { path: '/schlafexperte/wil-sg', hits: 412, lastSeen: '13:58' },
  { path: '/matratzen-test-2025', hits: 296, lastSeen: '13:41' },
  { path: '/aktion/black-friday', hits: 251, lastSeen: '13:55' },
  { path: '/kontakt.html', hits: 188, lastSeen: '12:20' },
  { path: '/fr/conseil/geneve', hits: 97, lastSeen: '11:02' },
  { path: '/filiale/schaffhausen-altstadt', hits: 64, lastSeen: '09:47' },
  { path: '/wp-login.php', hits: 51, lastSeen: '13:12' },
]

export const members: Member[] = [
  { name: 'Mike Wallner', email: 'mike@coderscantina.com', role: 'owner', lastSeen: 'Now', passkeys: 2, you: true },
  { name: 'Sabine Gruber', email: 's.gruber@gesundheitshaus.ch', role: 'owner', lastSeen: 'Yesterday', passkeys: 1 },
  { name: 'Jonas Frei', email: 'j.frei@gesundheitshaus.ch', role: 'editor', lastSeen: '3 days ago', passkeys: 2 },
  { name: 'Lea Brunner', email: 'lea@brunner-seo.ch', role: 'editor', lastSeen: 'Nov 18', passkeys: 1 },
  { name: 'Marco Keller', email: 'm.keller@gesundheitshaus.ch', role: 'viewer', lastSeen: 'Nov 9', passkeys: 1 },
]

export const invites: Invite[] = [
  { role: 'editor', email: 'n.baumann@gesundheitshaus.ch', createdBy: 'Sabine Gruber', expires: 'in 6 days', link: 'https://redirect.coderscantina.com/join/7Hq2-xK9p' },
  { role: 'viewer', createdBy: 'Mike Wallner', expires: 'in 2 days', link: 'https://redirect.coderscantina.com/join/Rm4c-T8wz' },
]

export const roleLabel: Record<Role, string> = { owner: 'Owner', editor: 'Editor', viewer: 'Viewer' }
export const roleHint: Record<Role, string> = {
  owner: 'Members, domains and rules',
  editor: 'Rules and imports',
  viewer: 'Rules and stats, read only',
}

export const audit: AuditEntry[] = [
  { who: 'Mike Wallner', what: 'added domain', subject: 'schlafteq.de', when: 'Yesterday 17:42' },
  { who: 'Jonas Frei', what: 'imported 138 rules into', subject: 'slaapteq.nl', when: 'Nov 27 10:15' },
  { who: 'Lea Brunner', what: 'changed rule', subject: '/schlafexperte/wien', when: 'Nov 26 16:03' },
  { who: 'Sabine Gruber', what: 'invited n.baumann@gesundheitshaus.ch as', subject: 'editor', when: 'Nov 26 09:30' },
  { who: 'API token "ci-import"', what: 'replaced 675 rules on', subject: 'schlafteq.ch', when: 'Nov 24 03:00' },
]

export const fmt = (n: number): string => n.toLocaleString('en-US')
export const fmtCompact = (n: number): string =>
  n >= 10000 ? `${(n / 1000).toFixed(1)}k` : n.toLocaleString('en-US')

/** A target without its scheme, for dense tables. The full URL stays in the title. */
export const bare = (url: string): string => url.replace(/^https:\/\//, '')

/** A target relative to `host` when it lives there, so a column can name the host once. */
export const onHost = (url: string, host: string): string => (url.startsWith(`https://${host}/`) ? url.slice(host.length + 8) : url)

/* Round 2: the live numbers the new shell shows. */

/** Requests per minute across the instance, the last 30 minutes, oldest first. */
export const perMinute: number[] = (() => {
  const rnd = seeded(91)
  return Array.from({ length: 30 }, (_, i) => Math.round(118 + Math.sin(i / 4) * 14 + rnd() * 22))
})()

/** Hits per day summed over a project's domains. */
export const projectDaily = (id: string): number[] =>
  Array.from({ length: 30 }, (_, i) => sum(projectDomains(id).map((d) => d.daily[i] ?? 0)))

/** The latest change per project, for the project cards. */
export const lastChange: Record<string, string> = {
  'coders-cantina': 'Mike Wallner changed rules, Nov 25',
  gesundheitshaus: 'Mike Wallner added schlafteq.de, yesterday',
  rockhouse: 'DNS changed elsewhere, Nov 25',
  'schmidt-automobile': 'Jonas Frei added 2 rules, Nov 21',
  motormobil: 'Target changed, Nov 19',
}

/** A certificate's expiry as a short date, for dense columns. */
export const shortDate = (iso: string): string =>
  new Date(`${iso}T12:00:00Z`).toLocaleDateString('en-US', { month: 'short', day: 'numeric', timeZone: 'UTC' })

/* Round 3: the same states and roles in words a client who visits twice a year understands. */

export const plainStatus: Record<DomainStatus, string> = {
  active: 'Working',
  'pending-dns': 'Needs a DNS change',
  invalid: 'Points to the wrong server',
  issuing: 'Getting certificate',
}

/** What each role can do, said plainly, for the role choices in the invite flow. */
export const roleExplain: Record<Role, { title: string; can: string }> = {
  viewer: { title: 'Viewer', can: 'Sees rules and visits. Changes nothing.' },
  editor: { title: 'Editor', can: 'Changes rules and imports lists. Can\'t add domains or people.' },
  owner: { title: 'Owner', can: 'Does everything, including domains and inviting people.' },
}
