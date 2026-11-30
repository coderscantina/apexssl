import type { MessageKey } from '@/plugins/i18n'

/** The top bar's destinations, in order. `owners` ones show only to owners of the picked project and admins. */
export const destinations = [
  { route: 'home', label: 'nav.home', icon: 'lucide:house' },
  { route: 'domains', label: 'nav.domains', icon: 'lucide:globe' },
  { route: 'rules', label: 'nav.rules', icon: 'lucide:signpost' },
  { route: 'try', label: 'nav.try', icon: 'lucide:flask-conical' },
  { route: 'members', label: 'nav.members', icon: 'lucide:users', owners: true },
  { route: 'settings', label: 'nav.settings', icon: 'lucide:settings', owners: true },
] as const satisfies ReadonlyArray<{ route: string; label: MessageKey; icon: string; owners?: boolean }>

/** A page inside a section, for the section's sub-navigation. */
export interface SubPage {
  route: string
  label: MessageKey
  /** Only for instance admins. */
  admin?: boolean
}

export const accountPages: readonly SubPage[] = [
  { route: 'account', label: 'nav.passkeys' },
  { route: 'appearance', label: 'nav.appearance' },
]

export const settingsPages: readonly SubPage[] = [
  { route: 'settings-tokens', label: 'settings.tokens' },
  { route: 'settings-activity', label: 'settings.activity' },
  { route: 'settings-users', label: 'settings.users', admin: true },
  { route: 'settings-projects', label: 'settings.projects', admin: true },
  { route: 'settings-instance', label: 'settings.instance', admin: true },
]
