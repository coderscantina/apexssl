import { createRouter, createWebHistory } from 'vue-router'

import { sessionQuery } from '@/composables/useSession'
import { type Access, guard } from '@/lib/guard'
import { queryClient } from '@/plugins/vue-query'

declare module 'vue-router' {
  interface RouteMeta {
    /** Renders without the app frame, for visitors who are not signed in. */
    bare?: boolean
    /** Who may open the route. Signed-in users by default. */
    access?: Access
    /** The top bar destination or menu a nested page belongs to. */
    section?: 'settings' | 'account' | 'domains' | 'rules' | 'try'
  }
}

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', name: 'home', component: () => import('@/pages/HomePage.vue') },
    { path: '/domains', name: 'domains', component: () => import('@/pages/DomainsPage.vue') },
    {
      path: '/domains/new',
      name: 'add-domain',
      component: () => import('@/pages/AddDomainPage.vue'),
      meta: { section: 'domains' },
    },
    {
      path: '/domains/:id',
      name: 'domain',
      component: () => import('@/pages/DomainPage.vue'),
      meta: { section: 'domains' },
    },
    {
      path: '/domains/:id/stats',
      name: 'domain-stats',
      component: () => import('@/pages/StatsPage.vue'),
      meta: { section: 'domains' },
    },
    {
      path: '/domains/:id/settings',
      name: 'domain-settings',
      component: () => import('@/pages/DomainSettingsPage.vue'),
      meta: { section: 'domains' },
    },
    {
      path: '/projects/:projectId/transfers/:id',
      name: 'transfer',
      component: () => import('@/pages/TransferPage.vue'),
      meta: { section: 'domains' },
    },
    { path: '/rules', name: 'rules', component: () => import('@/pages/RulesPage.vue') },
    {
      path: '/rules/:domainId',
      name: 'rules-domain',
      component: () => import('@/pages/RulesPage.vue'),
      meta: { section: 'rules' },
    },
    { path: '/try', name: 'try', component: () => import('@/pages/TryPage.vue') },
    {
      path: '/try/:domainId',
      name: 'try-domain',
      component: () => import('@/pages/TryPage.vue'),
      meta: { section: 'try' },
    },
    { path: '/members', name: 'members', component: () => import('@/pages/MembersPage.vue') },
    { path: '/settings', name: 'settings', redirect: { name: 'settings-tokens' } },
    {
      path: '/settings/tokens',
      name: 'settings-tokens',
      component: () => import('@/pages/settings/TokensPage.vue'),
      meta: { section: 'settings' },
    },
    {
      path: '/settings/activity',
      name: 'settings-activity',
      component: () => import('@/pages/settings/ActivityPage.vue'),
      meta: { section: 'settings' },
    },
    {
      path: '/settings/instance',
      name: 'settings-instance',
      component: () => import('@/pages/settings/InstanceActivityPage.vue'),
      meta: { section: 'settings', access: 'admin' },
    },
    {
      path: '/settings/users',
      name: 'settings-users',
      component: () => import('@/pages/settings/UsersPage.vue'),
      meta: { section: 'settings', access: 'admin' },
    },
    {
      path: '/settings/projects',
      name: 'settings-projects',
      component: () => import('@/pages/settings/ProjectsPage.vue'),
      meta: { section: 'settings', access: 'admin' },
    },
    {
      path: '/account',
      name: 'account',
      component: () => import('@/pages/account/AccountPage.vue'),
      meta: { section: 'account' },
    },
    {
      path: '/account/appearance',
      name: 'appearance',
      component: () => import('@/pages/account/AppearancePage.vue'),
      meta: { section: 'account' },
    },
    {
      path: '/sign-in',
      name: 'sign-in',
      component: () => import('@/pages/SignInPage.vue'),
      meta: { bare: true, access: 'signed-out' },
    },
    {
      path: '/invite',
      name: 'invite',
      component: () => import('@/pages/InvitePage.vue'),
      meta: { bare: true, access: 'anyone' },
    },
    {
      path: '/recover',
      name: 'recover',
      component: () => import('@/pages/RecoverPage.vue'),
      meta: { bare: true, access: 'anyone' },
    },
    { path: '/:rest(.*)*', redirect: { name: 'home' } },
  ],
})

router.beforeEach(async (to) => {
  // An unreachable API counts as signed out: sign-in is where its error shows.
  const me = await queryClient.ensureQueryData(sessionQuery).catch(() => null)
  return guard(to, me?.user ?? null)
})
