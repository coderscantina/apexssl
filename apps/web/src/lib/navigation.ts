import type { MessageKey } from '@/plugins/i18n'

/** The top bar's destinations, in order. */
export const destinations = [
  { route: 'home', label: 'nav.home', icon: 'lucide:house' },
  { route: 'domains', label: 'nav.domains', icon: 'lucide:globe' },
  { route: 'rules', label: 'nav.rules', icon: 'lucide:signpost' },
  { route: 'members', label: 'nav.members', icon: 'lucide:users' },
  { route: 'settings', label: 'nav.settings', icon: 'lucide:settings' },
] as const satisfies ReadonlyArray<{ route: string; label: MessageKey; icon: string }>
