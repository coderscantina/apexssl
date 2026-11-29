<script setup lang="ts">
import InviteFlow from '~/components/blocks/InviteFlow.vue'
import MembersBody from '~/components/blocks/MembersBody.vue'
import ScopeShell from '~/components/frame/ScopeShell.vue'
import { Button } from '~/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '~/components/ui/dialog'
</script>

<template>
  <ScopeShell
    tab="Members"
    project="gesundheitshaus"
  >
    <MembersBody />
  </ScopeShell>
  <Dialog :open="true">
    <DialogContent
      class="max-w-[440px] gap-0 max-sm:max-w-[calc(100%-1.5rem)] rounded-panel border border-hairline p-0 max-sm:px-0"
      :scroll-body="false"
      @open-auto-focus.prevent
    >
      <div class="px-6 pt-6 pb-5 select-none">
        <DialogTitle class="text-lg leading-7 font-semibold text-primary">Invite to Gesundheitshaus</DialogTitle>
        <DialogDescription class="mt-1 text-sm text-muted">They join with a passkey, no password.</DialogDescription>
      </div>
      <div class="min-h-0 flex-1 overflow-y-auto px-6 pb-6">
        <InviteFlow />
      </div>
      <div class="flex justify-end rounded-b-panel border-t border-hairline bg-surface px-6 py-3.5">
        <Button
          variant="fill"
          class="h-9 px-4"
          >Done</Button
        >
      </div>
    </DialogContent>
  </Dialog>
</template>
