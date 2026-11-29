<script setup lang="ts">
import { instance } from '~/data/mock'

/** Public pages in the round 2 look: the mark top left, the content centered, a quiet footer. */
</script>

<template>
  <div class="flex min-h-svh flex-col bg-sidebar text-foreground">
    <header class="flex h-16 shrink-0 items-center px-5 sm:px-8">
      <span class="flex items-center gap-2 text-[0.9375rem] font-semibold tracking-tight text-primary select-none">
        <svg
          class="size-[19px]"
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          stroke-width="2.4"
          stroke-linecap="round"
          stroke-linejoin="round"
          aria-hidden="true"
        >
          <path d="M3 14.5 10 3.5l7 11" />
          <path d="M2.5 18h15" />
        </svg>
        ApexSSL
      </span>
    </header>
    <main class="flex flex-1 flex-col items-center justify-center px-4 pt-6 pb-20">
      <slot />
    </main>
    <footer class="flex h-14 shrink-0 items-center justify-between gap-4 border-t border-hairline px-5 text-xs text-muted select-none sm:px-8">
      <span class="truncate">{{ instance.host }}</span>
      <span class="shrink-0 tabular-nums">ApexSSL {{ instance.version }}</span>
    </footer>
  </div>
</template>
