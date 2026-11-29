import type { Component } from 'vue'

type Loader = () => Promise<{ default: Component }>

/** Round 2 renders in the monochrome look (`mono.css`), round 3 in one of two bold palettes (`bold.css`). */
export type Look = 'mono' | 'mint' | 'fuchsia'

export interface Variant {
  key: string
  title: string
  load: Loader
  look?: Look
}

/** Round 3: one layout per surface in both palettes, so the palette is the only axis between m and f. */
const bold = (title: string, load: Loader): Variant[] => [
  { key: 'm', title: `${title}, mint`, load, look: 'mint' },
  { key: 'f', title: `${title}, fuchsia`, load, look: 'fuchsia' },
]

export interface Surface {
  key: string
  title: string
  variants: Variant[]
}

/** Every surface and its variants. The index page and the router both read this list. */
export const surfaces: Surface[] = [
  {
    key: 'home',
    title: 'Home',
    variants: bold('What needs you, then your domains', () => import('~/pages/bold/Home.vue')),
  },
  {
    key: 'shell',
    title: 'Project overview',
    variants: [
      { key: 'a', title: 'Sidebar with domains table', load: () => import('~/pages/shell/A.vue') },
      { key: 'b', title: 'Domain list and detail', load: () => import('~/pages/shell/B.vue') },
      { key: 'c', title: 'Top bar, all projects', load: () => import('~/pages/shell/C.vue') },
      { key: 'd', title: 'Scope bar and tabs, grouped table', load: () => import('~/pages/shell/D.vue'), look: 'mono' },
      { key: 'e', title: 'Scope bar and tabs, project cards over table', load: () => import('~/pages/shell/E.vue'), look: 'mono' },
    ],
  },
  {
    key: 'onboarding',
    title: 'Add a domain',
    variants: [
      { key: 'a', title: 'Stepper dialog', load: () => import('~/pages/onboarding/A.vue') },
      { key: 'b', title: 'Inline in the list', load: () => import('~/pages/onboarding/B.vue') },
      { key: 'c', title: 'Side sheet checklist', load: () => import('~/pages/onboarding/C.vue') },
      { key: 'd', title: 'Inline row in the new shell', load: () => import('~/pages/onboarding/D.vue'), look: 'mono' },
      ...bold('Guided page', () => import('~/pages/bold/Onboarding.vue')),
    ],
  },
  {
    key: 'rules',
    title: 'Rules editor',
    variants: [
      { key: 'a', title: 'One table, tester docked', load: () => import('~/pages/rules/A.vue') },
      { key: 'b', title: 'Sections per rule type', load: () => import('~/pages/rules/B.vue') },
      { key: 'c', title: 'Dense grid with unmatched paths', load: () => import('~/pages/rules/C.vue') },
      { key: 'd', title: 'Dense grid in the new shell', load: () => import('~/pages/rules/D.vue'), look: 'mono' },
      ...bold('Rules as sentences, tester on top', () => import('~/pages/bold/Rules.vue')),
    ],
  },
  {
    key: 'signin',
    title: 'Sign in and invite',
    variants: [
      { key: 'a', title: 'Centered card', load: () => import('~/pages/signin/A.vue') },
      { key: 'b', title: 'Split with product panel', load: () => import('~/pages/signin/B.vue') },
      { key: 'c', title: 'Minimal sign in', load: () => import('~/pages/signin/C.vue'), look: 'mono' },
      { key: 'd', title: 'Minimal invite accept', load: () => import('~/pages/signin/D.vue'), look: 'mono' },
      ...bold('One passkey action', () => import('~/pages/bold/SignIn.vue')),
    ],
  },
  {
    key: 'members',
    title: 'Members and roles',
    variants: [
      { key: 'a', title: 'Table', load: () => import('~/pages/members/A.vue') },
      { key: 'b', title: 'Cards', load: () => import('~/pages/members/B.vue') },
      { key: 'c', title: 'Table, invite in a side sheet', load: () => import('~/pages/members/C.vue'), look: 'mono' },
      { key: 'd', title: 'Table, invite in a dialog', load: () => import('~/pages/members/D.vue'), look: 'mono' },
      ...bold('People, invite with role choices', () => import('~/pages/bold/Members.vue')),
    ],
  },
]
