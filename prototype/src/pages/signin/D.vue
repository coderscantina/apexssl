<script setup lang="ts">
import GuestFrame from '~/components/frame/GuestFrame.vue'
import Mark from '~/components/frame/Mark.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Input } from '~/components/ui/input'
import { Label } from '~/components/ui/label'
</script>

<template>
  <GuestFrame>
    <div class="flex w-full max-w-[360px] flex-col">
      <div class="flex flex-col items-center text-center select-none">
        <div class="flex items-center gap-2">
          <Mark
            label="SG"
            round
            :size="40"
          />
          <span
            class="w-6 border-t border-dashed border-border-strong"
            aria-hidden="true"
          />
          <Mark
            label="G"
            :size="40"
            class="rounded-[10px]"
          />
        </div>
        <p class="mt-5 text-sm text-muted">Sabine Gruber invited you to</p>
        <h1 class="mt-1 text-[1.75rem] leading-9 font-semibold tracking-tight text-primary">Join Gesundheitshaus</h1>
        <p class="mt-2 text-sm text-muted">You join as editor: rules and imports on 4 domains.</p>
      </div>
      <form
        class="mt-8 flex flex-col gap-4"
        @submit.prevent
      >
        <div class="flex flex-col gap-1.5">
          <Label
            for="name"
            class="text-sm font-medium text-primary"
            >Name</Label
          >
          <Input
            id="name"
            model-value="Nina Baumann"
            autocomplete="name"
            class="h-10 text-sm shadow-none"
          />
        </div>
        <div class="flex flex-col gap-1.5">
          <Label
            for="email"
            class="text-sm font-medium text-primary"
            >Email</Label
          >
          <Input
            id="email"
            model-value="n.baumann@gesundheitshaus.ch"
            autocomplete="username webauthn"
            readonly
            class="h-10 text-sm shadow-none"
          />
        </div>
        <Button
          variant="accent"
          class="mt-2 h-12 w-full rounded-control text-[0.9375rem] shadow-none"
        >
          <Icon name="lucide:fingerprint-pattern" />
          Create passkey and join
        </Button>
        <p class="text-center text-sm text-muted select-none">This invite expires in 6 days.</p>
      </form>
      <p class="mt-8 text-center text-sm text-muted select-none">
        Have an account already?
        <a
          href="#"
          class="font-medium text-primary underline-offset-4 hover:underline"
          >Sign in with a passkey</a
        >
      </p>
    </div>
  </GuestFrame>
</template>
