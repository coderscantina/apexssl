<script setup lang="ts">
import Brand from '~/components/app/Brand.vue'
import JumpField from '~/components/app/JumpField.vue'
import UserButton from '~/components/app/UserButton.vue'

/** Variant frame: navigation in the top bar, the canvas inset below it, no sidebar. */
defineProps<{ active: string }>()

const items = ['Domains', 'Projects', 'Stats', 'Audit log', 'Users', 'Instance']
</script>

<template>
  <div class="flex h-svh flex-col bg-sidebar">
    <header
      data-frame
      class="flex h-shell-header shrink-0 items-center gap-6 px-3 select-none lg:px-4"
    >
      <Brand />
      <nav
        aria-label="Main"
        class="scroll-fade-x flex min-w-0 flex-1 items-center gap-1"
      >
        <a
          v-for="item in items"
          :key="item"
          href="#"
          class="flex h-9 shrink-0 items-center rounded-control px-3 text-[0.9375rem] transition-colors"
          :class="item === active ? 'bg-nav-active font-medium text-nav-active-foreground' : 'text-sidebar-muted hover:bg-fill hover:text-sidebar-accent-foreground'"
          :aria-current="item === active ? 'page' : undefined"
          >{{ item }}</a
        >
      </nav>
      <div class="w-[260px] max-md:hidden">
        <JumpField />
      </div>
      <UserButton />
    </header>
    <div class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-surface lg:mx-shell-inset lg:mb-shell-inset lg:rounded-canvas">
      <slot />
    </div>
  </div>
</template>
