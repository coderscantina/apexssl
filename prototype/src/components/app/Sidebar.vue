<script setup lang="ts">
import Brand from '~/components/app/Brand.vue'
import ProjectSwitcher from '~/components/app/ProjectSwitcher.vue'
import Icon from '~/components/Icon.vue'
import { instance } from '~/data/mock'
import type { IconName } from '~/lib/icons'

export type NavKey = 'domains' | 'stats' | 'members' | 'tokens' | 'audit' | 'settings'

defineProps<{ active: NavKey; projectId: string }>()

const items: { key: NavKey; label: string; icon: IconName; badge?: number }[] = [
  { key: 'domains', label: 'Domains', icon: 'lucide:globe', badge: 1 },
  { key: 'stats', label: 'Stats', icon: 'lucide:chart-column' },
  { key: 'audit', label: 'Audit log', icon: 'lucide:scroll-text' },
  { key: 'members', label: 'Members', icon: 'lucide:users' },
  { key: 'tokens', label: 'API tokens', icon: 'lucide:key-round' },
  { key: 'settings', label: 'Settings', icon: 'lucide:settings' },
]

const instanceItems: { label: string; icon: IconName }[] = [
  { label: 'Users', icon: 'lucide:user-round-cog' },
  { label: 'Instance', icon: 'lucide:server' },
]
</script>

<template>
  <aside
    data-frame
    class="hidden w-[248px] shrink-0 flex-col bg-sidebar px-3 text-sidebar-foreground select-none lg:flex"
  >
    <div class="flex h-shell-header shrink-0 items-center px-1">
      <Brand />
    </div>
    <ProjectSwitcher :project-id="projectId" />
    <nav
      aria-label="Project"
      class="mt-4 flex flex-col gap-0.5"
    >
      <a
        v-for="item in items"
        :key="item.key"
        href="#"
        class="flex h-shell-nav items-center gap-3 rounded-control px-3 text-[0.9375rem] transition-colors"
        :class="item.key === active ? 'bg-nav-active font-medium text-nav-active-foreground' : 'text-sidebar-muted hover:bg-fill hover:text-sidebar-accent-foreground'"
        :aria-current="item.key === active ? 'page' : undefined"
      >
        <Icon
          :name="item.icon"
          size="16"
          class="shrink-0"
        />
        <span class="flex-1 truncate">{{ item.label }}</span>
        <span
          v-if="item.badge"
          class="grid size-5 place-items-center rounded-full bg-accent text-2xs font-semibold text-accent-foreground tabular-nums"
          :aria-label="`${item.badge} needs you`"
          >{{ item.badge }}</span
        >
      </a>
    </nav>
    <p class="mt-6 mb-1.5 px-3 text-[0.8125rem] text-sidebar-muted">Instance</p>
    <nav
      aria-label="Instance"
      class="flex flex-col gap-0.5"
    >
      <a
        v-for="item in instanceItems"
        :key="item.label"
        href="#"
        class="flex h-shell-nav items-center gap-3 rounded-control px-3 text-[0.9375rem] text-sidebar-muted transition-colors hover:bg-fill hover:text-sidebar-accent-foreground"
      >
        <Icon
          :name="item.icon"
          size="16"
          class="shrink-0"
        />
        {{ item.label }}
      </a>
    </nav>
    <div class="mt-auto flex items-center justify-between border-t border-sidebar-border px-2 py-3 text-2xs text-sidebar-muted">
      <span class="truncate">{{ instance.host }}</span>
      <span class="tabular-nums">v{{ instance.version }}</span>
    </div>
  </aside>
</template>
