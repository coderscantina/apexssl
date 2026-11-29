<script setup lang="ts">
import Brand from '~/components/app/Brand.vue'
import Icon from '~/components/Icon.vue'
import { surfaces } from '~/variants'

const dark = ref(document.documentElement.classList.contains('dark'))
const toggle = () => {
  dark.value = !dark.value
  document.documentElement.classList.toggle('dark', dark.value)
  document.documentElement.style.colorScheme = dark.value ? 'dark' : 'light'
  try {
    localStorage.setItem('theme', dark.value ? 'dark' : 'light')
  } catch {
    // Theme still applies for this page.
  }
}
</script>

<template>
  <div class="min-h-svh bg-sidebar px-4 py-10 select-none">
    <div class="mx-auto max-w-3xl">
      <div class="flex items-center justify-between">
        <Brand />
        <button
          type="button"
          class="flex h-8 cursor-pointer items-center gap-2 rounded-md bg-fill px-3 text-sm text-primary hover:bg-fill-strong"
          @click="toggle"
        >
          <Icon :name="dark ? 'lucide:sun' : 'lucide:moon'" />
          {{ dark ? 'Light' : 'Dark' }}
        </button>
      </div>
      <h1 class="mt-8 text-2xl font-semibold text-primary">Design variants, rounds 1 and 2</h1>
      <p class="mt-1 text-sm text-muted">Throwaway prototype on mock data. Round 2 variants use the monochrome look.</p>
      <div class="mt-8 grid gap-4">
        <section
          v-for="s in surfaces"
          :key="s.key"
          class="rounded-panel border border-hairline bg-card"
        >
          <h2 class="px-4.5 pt-4 pb-2 text-[1.0625rem] font-semibold text-primary">{{ s.title }}</h2>
          <RouterLink
            v-for="v in s.variants"
            :key="v.key"
            :to="`/v/${s.key}/${v.key}`"
            class="flex h-12 items-center gap-3 border-t border-divider px-4.5 text-sm text-foreground transition-colors hover:bg-fill/60"
          >
            <span class="w-5 font-semibold text-primary uppercase">{{ v.key }}</span>
            <span class="flex-1">{{ v.title }}</span>
            <span class="font-mono text-xs text-muted">/v/{{ s.key }}/{{ v.key }}</span>
          </RouterLink>
        </section>
      </div>
    </div>
  </div>
</template>
