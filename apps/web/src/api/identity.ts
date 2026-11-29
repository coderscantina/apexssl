import type {
  Account,
  AccountUpdate,
  Ceremony,
  InviteAccepted,
  InvitePreview,
  InviteStart,
  LinkFinish,
  Me,
  Page,
  Passkey,
  PasskeyFinish,
  RecoveryPreview,
  Session,
} from '@/generated'

import { api } from './index'

/** Sign-in, the signed-in account, its passkeys and sessions, and the invite and recovery links. */
export const identity = {
  me: () => api.request<Me>('GET', '/session'),
  signInStart: () => api.request<Ceremony>('POST', '/session/start'),
  signInFinish: (body: { challenge_id: string; credential: object }) =>
    api.request<Me>('POST', '/session/finish', { body }),
  signOut: () => api.request<void>('DELETE', '/session'),

  sessions: () => api.request<Page<Session>>('GET', '/sessions'),
  revokeSession: (id: string) => api.request<void>('DELETE', `/sessions/${id}`),
  updateAccount: (body: AccountUpdate) => api.request<Account>('PATCH', '/account', { body }),

  passkeys: () => api.request<Page<Passkey>>('GET', '/passkeys'),
  passkeyStart: () => api.request<Ceremony>('POST', '/passkeys/start'),
  passkeyFinish: (body: PasskeyFinish) => api.request<Passkey>('POST', '/passkeys/finish', { body }),
  renamePasskey: (id: string, name: string) => api.request<Passkey>('PATCH', `/passkeys/${id}`, { body: { name } }),
  removePasskey: (id: string) => api.request<void>('DELETE', `/passkeys/${id}`),

  inviteLookup: (token: string) => api.request<InvitePreview>('POST', '/invites/lookup', { body: { token } }),
  inviteStart: (body: InviteStart) => api.request<Ceremony>('POST', '/invites/start', { body }),
  inviteFinish: (body: LinkFinish) => api.request<Me>('POST', '/invites/finish', { body }),
  inviteAccept: (token: string) => api.request<InviteAccepted>('POST', '/invites/accept', { body: { token } }),

  recoveryLookup: (token: string) => api.request<RecoveryPreview>('POST', '/recovery/lookup', { body: { token } }),
  recoveryStart: (token: string) => api.request<Ceremony>('POST', '/recovery/start', { body: { token } }),
  recoveryFinish: (body: LinkFinish) => api.request<Me>('POST', '/recovery/finish', { body }),
}
