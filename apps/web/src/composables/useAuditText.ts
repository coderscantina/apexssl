import type { AuditEntry } from '@/generated'
import { dayKey, formatDay } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

/** Entries newest first, with a day heading wherever the local day changes. */
export function byDay(entries: AuditEntry[]): { day: string; label: string; entries: AuditEntry[] }[] {
  const groups: { day: string; label: string; entries: AuditEntry[] }[] = []
  for (const entry of entries) {
    const day = dayKey(entry.at)
    const last = groups.at(-1)
    if (last?.day === day) last.entries.push(entry)
    else groups.push({ day, label: formatDay(entry.at), entries: [entry] })
  }
  return groups
}

export interface AuditChange {
  field: string
  before: string
  after: string
}

/** How audit entries read: who did it, what they did as a sentence, and which fields changed. */
export function useAuditText() {
  const { t, te } = useI18n()

  function actor(entry: AuditEntry): string {
    if (entry.actor.kind === 'cli') return t('activity.actors.cli')
    if (entry.actor.kind === 'system') return t('activity.actors.system')
    return entry.actor.name
  }

  function what(entry: AuditEntry): string {
    const target = entry.target.label
    const { after } = entry
    if (entry.action === 'invite.create' && after && 'role' in after && after.role === 'admin') {
      const email = 'email' in after && typeof after.email === 'string' ? after.email : null
      return email ? t('activity.actions.invite_admin_for', { target: email }) : t('activity.actions.invite_admin')
    }
    const key = `activity.actions.${entry.action.replaceAll('.', '_')}`
    return te(key) ? t(key, { target }) : t('activity.actions.other', { action: entry.action, target })
  }

  function value(raw: unknown): string {
    if (raw === null || raw === undefined || raw === '') return t('states.none')
    if (typeof raw === 'boolean') return raw ? t('activity.yes') : t('activity.no')
    if (Array.isArray(raw)) return raw.map(value).join(', ')
    return typeof raw === 'object' ? JSON.stringify(raw) : String(raw)
  }

  /** The fields an update or delete changed. Creates name their target already, so they list none. */
  function changes(entry: AuditEntry): AuditChange[] {
    const before: Record<string, unknown> = entry.before ? { ...entry.before } : {}
    const after: Record<string, unknown> = entry.after ? { ...entry.after } : {}
    if (!entry.before) return []
    return [...new Set([...Object.keys(before), ...Object.keys(after)])]
      .filter((field) => value(before[field]) !== value(after[field]) && value(before[field]) !== entry.target.label)
      .map((field) => {
        const key = `activity.fields.${field}`
        return { field: te(key) ? t(key) : field, before: value(before[field]), after: value(after[field]) }
      })
  }

  return { actor, what, changes }
}
