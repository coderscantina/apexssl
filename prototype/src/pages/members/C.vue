<script setup lang="ts">
import InviteFlow from '~/components/blocks/InviteFlow.vue'
import MembersBody from '~/components/blocks/MembersBody.vue'
import ScopeShell from '~/components/frame/ScopeShell.vue'
import { Button } from '~/components/ui/button'
import { Sheet, SheetContent, SheetDescription, SheetTitle } from '~/components/ui/sheet'
</script>

<template>
  <ScopeShell
    tab="Members"
    project="gesundheitshaus"
  >
    <MembersBody />
  </ScopeShell>
  <Sheet :open="true">
    <SheetContent
      side="right"
      class="flex w-full flex-col gap-0 p-0 sm:max-w-[440px]"
      @open-auto-focus.prevent
    >
      <div class="border-b border-hairline px-6 pt-6 pb-5 select-none">
        <SheetTitle class="text-lg font-semibold text-primary">Invite to Gesundheitshaus</SheetTitle>
        <SheetDescription class="mt-1 text-sm text-muted">They join with a passkey, no password.</SheetDescription>
      </div>
      <div class="min-h-0 flex-1 overflow-y-auto px-6 py-6">
        <InviteFlow />
      </div>
      <div class="flex justify-end border-t border-hairline px-6 py-4">
        <Button
          variant="fill"
          class="h-9 px-4"
          >Done</Button
        >
      </div>
    </SheetContent>
  </Sheet>
</template>
