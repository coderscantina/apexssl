import { ApiError, NetworkError } from '@/api'
import type { ErrorCode } from '@/generated'
import { PasskeyError, type PasskeyProblem } from '@/lib/webauthn'
import { type MessageKey, useI18n } from '@/plugins/i18n'

const { t } = useI18n()

const byCode: Partial<Record<ErrorCode, MessageKey>> = {
  unauthenticated: 'errors.unauthenticated',
  bad_origin: 'errors.badOrigin',
  not_found: 'errors.notFound',
  passkey_failed: 'errors.passkeyFailed',
  link_used: 'errors.linkUsed',
  link_revoked: 'errors.linkRevoked',
  link_expired: 'errors.linkExpired',
  email_taken: 'errors.emailTaken',
  already_member: 'errors.alreadyMember',
  last_owner: 'errors.lastOwner',
  last_admin: 'errors.lastAdmin',
  last_passkey: 'errors.lastPasskey',
  rate_limited: 'errors.rateLimited',
  domain_exists: 'errors.domainExists',
  domain_conflict: 'errors.domainConflict',
  rule_exists: 'errors.ruleExists',
  too_large: 'errors.tooLarge',
}

const byProblem: Record<PasskeyProblem, MessageKey> = {
  cancelled: 'errors.passkeyCancelled',
  exists: 'errors.passkeyExists',
  unsupported: 'errors.passkeyUnsupported',
}

/**
 * One plain sentence for any failure a screen shows. `overrides` lets a screen word a code for
 * its context, such as `not_found` on an invite link. A `validation` refusal names the field, so
 * the server's own message is the most useful one.
 */
export function describeError(error: unknown, overrides: Partial<Record<ErrorCode, MessageKey>> = {}): string {
  if (error instanceof PasskeyError) return t(byProblem[error.problem])
  if (error instanceof NetworkError) return t('errors.network')
  if (!(error instanceof ApiError)) return t('errors.generic')
  const { code, required_role: role, message } = error.body
  if (code === 'unknown') return t('errors.generic')
  const key = overrides[code] ?? byCode[code]
  if (key) return t(key)
  if (code === 'forbidden') return role ? t('errors.forbiddenRole', { role: t(`roles.${role}`) }) : t('errors.forbidden')
  if (code === 'validation' && message) return `${message.charAt(0).toUpperCase()}${message.slice(1)}.`
  return t('errors.generic')
}

/** True for a refusal with one of these codes. */
export const hasCode = (error: unknown, ...codes: ErrorCode[]): boolean =>
  error instanceof ApiError && codes.some((code) => code === error.code)

/**
 * The request field a refusal is about, so a form shows it on that field: `validation` names
 * it, and `fields` maps codes about one field (such as `domain_exists` on `name`) to it.
 */
export function fieldOf(error: unknown, fields: Partial<Record<ErrorCode, string>> = {}): string | null {
  if (!(error instanceof ApiError)) return null
  const { code, field } = error.body
  return (code === 'unknown' ? undefined : fields[code]) ?? field ?? null
}
