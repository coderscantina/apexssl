<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Input } from '~/components/ui/input'
import { Label } from '~/components/ui/label'

/** Accepting an invite: the passkey is created on this device, no password. */
</script>

<template>
  <div class="flex flex-col">
    <p class="flex items-center gap-2.5 text-sm text-muted select-none">
      <span class="grid size-7 place-items-center rounded-full bg-fill-strong text-xs font-semibold text-primary">SG</span>
      Sabine Gruber invited you
    </p>
    <h1 class="mt-4 text-2xl font-semibold text-primary select-none">Join Gesundheitshaus as editor</h1>
    <p class="mt-1.5 text-sm text-muted select-none">Editors change rules and run imports on 4 domains.</p>
    <form
      class="mt-7 flex flex-col gap-4"
      @submit.prevent
    >
      <div class="flex flex-col gap-1.5">
        <Label
          for="name"
          class="text-sm text-foreground"
          >Name</Label
        >
        <Input
          id="name"
          model-value="Nina Baumann"
          autocomplete="name"
          class="h-10 text-sm"
        />
      </div>
      <div class="flex flex-col gap-1.5">
        <Label
          for="email"
          class="text-sm text-foreground"
          >Email</Label
        >
        <Input
          id="email"
          model-value="n.baumann@gesundheitshaus.ch"
          autocomplete="username webauthn"
          readonly
          class="h-10 text-sm"
        />
      </div>
      <Button
        variant="accent"
        size="lg"
        class="mt-2 h-11 w-full text-[0.9375rem]"
      >
        <Icon name="lucide:fingerprint-pattern" />
        Create passkey and join
      </Button>
      <p class="text-center text-sm text-muted select-none">No password. Your device keeps the passkey.</p>
    </form>
    <div class="mt-7 border-t border-hairline pt-5 text-center text-sm text-muted select-none">
      Have an account already?
      <a
        href="#"
        class="font-medium text-primary underline-offset-4 hover:underline"
        >Sign in with a passkey</a
      >
    </div>
  </div>
</template>
