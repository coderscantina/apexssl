import type {
  AdminProject,
  AdminUser,
  AuditEntry,
  Invite,
  InviteCreated,
  LinkCreated,
  Member,
  Page,
  Project,
  ProjectInviteCreate,
  Role,
  Token,
  TokenCreate,
  TokenCreated,
} from '@/generated'

import { api } from './index'

/** Projects and what lives in one: members, invites, API tokens, the audit log. */
export const projects = {
  list: () => api.request<Page<Project>>('GET', '/projects'),
  create: (name: string) => api.request<Project>('POST', '/projects', { body: { name } }),
  remove: (id: string) => api.request<void>('DELETE', `/projects/${id}`),

  members: (id: string) => api.request<Page<Member>>('GET', `/projects/${id}/members`),
  updateMember: (id: string, userId: string, role: Role) =>
    api.request<Member>('PATCH', `/projects/${id}/members/${userId}`, { body: { role } }),
  removeMember: (id: string, userId: string) => api.request<void>('DELETE', `/projects/${id}/members/${userId}`),

  invites: (id: string) => api.request<Page<Invite>>('GET', `/projects/${id}/invites`),
  createInvite: (id: string, body: ProjectInviteCreate) =>
    api.request<InviteCreated>('POST', `/projects/${id}/invites`, { body }),
  revokeInvite: (id: string, inviteId: string) => api.request<void>('DELETE', `/projects/${id}/invites/${inviteId}`),

  tokens: (id: string) => api.request<Page<Token>>('GET', `/projects/${id}/tokens`),
  createToken: (id: string, body: TokenCreate) => api.request<TokenCreated>('POST', `/projects/${id}/tokens`, { body }),
  revokeToken: (id: string, tokenId: string) => api.request<void>('DELETE', `/projects/${id}/tokens/${tokenId}`),

  audit: (id: string, cursor?: string) =>
    api.request<Page<AuditEntry>>('GET', `/projects/${id}/audit`, { query: { cursor, limit: 50 } }),
}

/** The instance admin's views of every user and project. */
export const admin = {
  users: () => api.request<Page<AdminUser>>('GET', '/admin/users', { query: { limit: 1000 } }),
  setAdmin: (id: string, isAdmin: boolean) =>
    api.request<AdminUser>('PATCH', `/admin/users/${id}`, { body: { is_admin: isAdmin } }),
  removeUser: (id: string) => api.request<void>('DELETE', `/admin/users/${id}`),
  recoveryLink: (id: string) => api.request<LinkCreated>('POST', `/admin/users/${id}/recovery-link`),

  invites: () => api.request<Page<Invite>>('GET', '/admin/invites'),
  createInvite: (email?: string) => api.request<InviteCreated>('POST', '/admin/invites', { body: { email } }),
  revokeInvite: (id: string) => api.request<void>('DELETE', `/admin/invites/${id}`),

  projects: () => api.request<Page<AdminProject>>('GET', '/admin/projects', { query: { limit: 1000 } }),
  /** Entries that belong to no project, newest first. */
  audit: (cursor?: string) => api.request<Page<AuditEntry>>('GET', '/admin/audit', { query: { cursor, limit: 50 } }),
}
