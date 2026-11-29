<script setup lang="ts">
import JumpField from '~/components/app/JumpField.vue'
import Sidebar, { type NavKey } from '~/components/app/Sidebar.vue'
import UserButton from '~/components/app/UserButton.vue'
import Brand from '~/components/app/Brand.vue'
import Icon from '~/components/Icon.vue'

/**
 * The frame from V1Per and Holocron: sidebar and top bar on the frame tone, one inset canvas.
 * `crumbs` is the path above the canvas; the last one is the current page.
 */
withDefaults(defineProps<{ active?: NavKey; projectId?: string; crumbs?: string[] }>(), {
  active: 'domains',
  projectId: 'gesundheitshaus',
  crumbs: () => [],
})
</script>

<template>
  <div class="flex h-svh bg-sidebar">
    <Sidebar
      :active="active"
      :project-id="projectId"
    />
    <div class="flex min-w-0 flex-1 flex-col">
      <header
        data-frame
        class="flex h-shell-header shrink-0 items-center gap-3 px-3 select-none lg:pr-shell-inset lg:pl-1"
      >
        <Brand
          compact
          class="lg:hidden"
        />
        <nav
          aria-label="Breadcrumb"
          class="flex min-w-0 flex-1 items-center gap-1.5 text-sm"
        >
          <template
            v-for="(crumb, i) in crumbs"
            :key="crumb"
          >
            <Icon
              v-if="i > 0"
              name="lucide:chevron-right"
              size="14"
              class="shrink-0 text-faint"
            />
            <a
              href="#"
              class="truncate rounded-md px-1.5 py-1 transition-colors hover:bg-fill"
              :class="i === crumbs.length - 1 ? 'font-medium text-primary' : 'text-muted'"
              >{{ crumb }}</a
            >
          </template>
        </nav>
        <div class="w-[260px] max-md:hidden">
          <JumpField />
        </div>
        <UserButton />
      </header>
      <div class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-surface lg:mr-shell-inset lg:mb-shell-inset lg:rounded-canvas">
        <slot />
      </div>
    </div>
  </div>
</template>
