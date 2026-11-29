<script setup lang="ts">
import BMark from '~/components/bold/BMark.vue'
import Icon from '~/components/Icon.vue'
import type { IconName } from '~/lib/icons'

/**
 * The round 3 frame: the mark, five plain destinations with icons, the scope and the avatar.
 * Below 1024px the destinations fold into a menu button.
 */
type Place = 'home' | 'domains' | 'rules' | 'members' | 'settings'
defineProps<{ active: Place; scope?: string }>()

const places: { key: Place; label: string; icon: IconName }[] = [
  { key: 'home', label: 'Home', icon: 'lucide:house' },
  { key: 'domains', label: 'Domains', icon: 'lucide:globe' },
  { key: 'rules', label: 'Rules', icon: 'lucide:signpost' },
  { key: 'members', label: 'Members', icon: 'lucide:users' },
  { key: 'settings', label: 'Settings', icon: 'lucide:settings' },
]
</script>

<template>
  <div class="flex min-h-svh flex-col bg-b-canvas text-b-ink">
    <header class="flex h-20 shrink-0 items-center gap-3 px-4 select-none sm:px-8">
      <a
        href="/v/home/m"
        class="mr-4 flex items-center gap-3"
        @click.prevent
      >
        <BMark />
        <span class="text-[1.375rem] font-bold tracking-tight">ApexSSL</span>
      </a>
      <nav
        class="flex items-center gap-1 max-lg:hidden"
        aria-label="Main"
      >
        <a
          v-for="p in places"
          :key="p.key"
          href="#"
          class="flex h-12 items-center gap-2.5 rounded-field px-4 text-body font-semibold transition-colors motion-safe:duration-100"
          :class="p.key === active ? 'bg-b-raised text-b-ink' : 'text-b-muted hover:bg-b-card hover:text-b-ink'"
          :aria-current="p.key === active ? 'page' : undefined"
          @click.prevent
        >
          <Icon
            :name="p.icon"
            size="20"
          />
          {{ p.label }}
        </a>
      </nav>
      <div class="ml-auto flex items-center gap-2">
        <button
          type="button"
          class="flex h-12 cursor-pointer items-center gap-2 rounded-field px-4 text-body font-semibold text-b-ink transition-colors hover:bg-b-card max-xl:hidden"
        >
          {{ scope ?? 'All projects' }}
          <Icon
            name="lucide:chevron-down"
            size="18"
            class="text-b-muted"
          />
        </button>
        <button
          type="button"
          class="grid size-12 cursor-pointer place-items-center rounded-field text-b-ink transition-colors hover:bg-b-card lg:hidden"
          aria-label="Menu"
        >
          <Icon
            name="lucide:menu"
            size="22"
          />
        </button>
        <span class="grid size-12 place-items-center rounded-full bg-b-raised text-body font-bold">MW</span>
      </div>
    </header>
    <slot />
  </div>
</template>
