<script setup lang="ts">
import GuestFrame from '~/components/frame/GuestFrame.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
</script>

<template>
  <GuestFrame>
    <div class="flex w-full max-w-[340px] flex-col items-center text-center">
      <h1 class="text-[1.75rem] leading-9 font-semibold tracking-tight text-primary select-none">Sign in to ApexSSL</h1>
      <p class="mt-2 text-sm text-muted select-none">Use the passkey on this device or on your phone.</p>
      <Button
        variant="accent"
        class="mt-8 h-12 w-full rounded-control text-[0.9375rem] shadow-none"
      >
        <Icon name="lucide:fingerprint-pattern" />
        Continue with a passkey
      </Button>
      <p class="mt-8 text-sm text-muted select-none">New here? Ask a project owner for an invite link.</p>
    </div>
  </GuestFrame>
</template>
