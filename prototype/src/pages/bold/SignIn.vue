<script setup lang="ts">
import BButton from '~/components/bold/BButton.vue'
import BMark from '~/components/bold/BMark.vue'
import Icon from '~/components/Icon.vue'
import { instance } from '~/data/mock'
</script>

<template>
  <div class="flex min-h-svh flex-col bg-b-canvas text-b-ink">
    <main class="flex flex-1 flex-col items-center justify-center px-4 py-16">
      <div class="flex w-full max-w-[480px] flex-col">
        <BMark :size="64" />
        <h1 class="mt-10 text-[3rem] leading-[1] font-heading tracking-tight select-none sm:text-[4.5rem]">Sign in to ApexSSL</h1>
        <p class="mt-5 text-body text-b-muted select-none">Use the passkey on this device or on your phone.</p>
        <BButton
          tone="accent"
          size="lg"
          class="mt-10 w-full"
        >
          <Icon name="lucide:fingerprint-pattern" />
          Sign in with a passkey
        </BButton>
        <p class="mt-8 text-body text-b-muted select-none">New here? Ask a project owner for an invite link.</p>
      </div>
    </main>
    <footer class="flex h-16 shrink-0 items-center justify-between gap-4 px-5 text-sm text-b-muted select-none sm:px-8">
      <span class="truncate">{{ instance.host }}</span>
      <span class="shrink-0 tabular-nums">ApexSSL {{ instance.version }}</span>
    </footer>
  </div>
</template>
