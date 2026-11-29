import { createRouter, createWebHistory } from 'vue-router'

import Index from '~/pages/Index.vue'
import { surfaces, type Look } from '~/variants'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', component: Index },
    ...surfaces.flatMap((s) =>
      s.variants.map((v) => ({ path: `/v/${s.key}/${v.key}`, component: v.load, meta: { title: `${s.title}, ${v.title}`, look: v.look } }))
    ),
  ],
})

declare module 'vue-router' {
  interface RouteMeta {
    title?: string
    look?: Look
  }
}
