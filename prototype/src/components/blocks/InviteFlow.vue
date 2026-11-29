<script setup lang="ts">
import CopyButton from '~/components/CopyButton.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Input } from '~/components/ui/input'
import { Label } from '~/components/ui/label'
import { segmentedItem, segmentedTrack } from '~/components/ui/segmented'
import { roleLabel, type Role } from '~/data/mock'
import { cn } from '~/lib/utils'

/** Pick a role, optionally bind the link to an email, create a single-use link. Shown after "Create". */
const roles: Role[] = ['owner', 'editor', 'viewer']
const picked = ref<Role>('editor')
const can: Record<Role, string> = {
  owner: 'Owners manage members, domains and rules.',
  editor: 'Editors change rules and run imports.',
  viewer: 'Viewers see rules and stats, and change nothing.',
}
const link = 'https://redirect.coderscantina.com/join/Kp7v-3Hdq'
</script>

<template>
  <div class="flex flex-col gap-5">
    <div class="flex flex-col gap-2">
      <span
        id="invite-role"
        class="text-sm font-medium text-primary select-none"
        >Role</span
      >
      <div
        :class="cn(segmentedTrack, 'grid w-full grid-cols-3')"
        role="radiogroup"
        aria-labelledby="invite-role"
      >
        <button
          v-for="r in roles"
          :key="r"
          type="button"
          role="radio"
          :aria-checked="picked === r"
          :class="segmentedItem({ size: 'md' })"
          @click="picked = r"
        >
          {{ roleLabel[r] }}
        </button>
      </div>
      <p class="text-sm text-muted select-none">{{ can[picked] }}</p>
    </div>
    <div class="flex flex-col gap-2">
      <Label
        for="invite-email"
        class="flex items-baseline justify-between text-sm font-medium text-primary"
        >Email <span class="font-normal text-muted">Optional</span></Label
      >
      <Input
        id="invite-email"
        model-value="n.baumann@gesundheitshaus.ch"
        type="email"
        class="h-10 text-sm shadow-none"
      />
    </div>
    <Button
      variant="accent"
      class="h-10 shadow-none"
    >
      <Icon name="lucide:link" />
      Create invite link
    </Button>
    <div class="rounded-control border border-hairline bg-surface p-3">
      <div class="flex min-w-0 items-center gap-2">
        <span class="min-w-0 flex-1 truncate font-mono text-primary">{{ link }}</span>
        <CopyButton
          :value="link"
          label="Copy invite link"
        />
      </div>
      <p class="mt-1 text-xs text-muted select-none">Single use, expires in 7 days.</p>
    </div>
  </div>
</template>
