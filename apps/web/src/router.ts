import { createRouter, createWebHistory } from 'vue-router'

declare module 'vue-router' {
  interface RouteMeta {
    /** Renders without the app frame, for visitors who are not signed in. */
    bare?: boolean
  }
}

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', name: 'home', component: () => import('@/pages/HomePage.vue') },
    { path: '/domains', name: 'domains', component: () => import('@/pages/DomainsPage.vue') },
    { path: '/rules', name: 'rules', component: () => import('@/pages/RulesPage.vue') },
    { path: '/members', name: 'members', component: () => import('@/pages/MembersPage.vue') },
    { path: '/settings', name: 'settings', component: () => import('@/pages/SettingsPage.vue') },
    { path: '/sign-in', name: 'sign-in', component: () => import('@/pages/SignInPage.vue'), meta: { bare: true } },
    { path: '/join/:token', name: 'join', component: () => import('@/pages/JoinPage.vue'), meta: { bare: true } },
  ],
})
