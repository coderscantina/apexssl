<script setup lang="ts">
import CopyButton from '~/components/CopyButton.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Input } from '~/components/ui/input'
import { roleHint, roleLabel, type Role } from '~/data/mock'

/** Pick a role, optionally bind the link to an email, create a single-use link. */
const roles: Role[] = ['editor', 'viewer', 'owner']
const picked = ref<Role>('editor')
const link = 'https://redirect.coderscantina.com/join/Kp7v-3Hdq'
</script>

<template>
  <div class="flex flex-col gap-4">
    <div
      role="radiogroup"
      aria-label="Role"
      class="flex flex-col gap-1.5"
    >
      <button
        v-for="r in roles"
        :key="r"
        type="button"
        role="radio"
        :aria-checked="picked === r"
        class="flex h-12 cursor-pointer items-center gap-3 rounded-control px-3.5 text-left transition-colors select-none"
        :class="picked === r ? 'bg-surface ring-2 ring-accent ring-inset' : 'bg-fill hover:bg-fill-strong'"
        @click="picked = r"
      >
        <span
          class="grid size-4 shrink-0 place-items-center rounded-full border"
          :class="picked === r ? 'border-accent bg-accent' : 'border-border-strong'"
        >
          <span
            v-if="picked === r"
            class="size-1.5 rounded-full bg-accent-foreground"
          />
        </span>
        <span class="text-sm font-medium text-primary">{{ roleLabel[r] }}</span>
        <span class="ml-auto truncate text-sm text-muted">{{ roleHint[r] }}</span>
      </button>
    </div>
    <Input
      placeholder="Email, optional"
      class="h-10 text-sm"
      aria-label="Email, optional"
    />
    <Button
      variant="accent"
      class="h-10"
    >
      <Icon name="lucide:link" />
      Create invite link
    </Button>
    <div class="rounded-control bg-fill py-2 pr-1.5 pl-3.5">
      <p class="text-xs text-muted select-none">New link, single use, expires in 7 days</p>
      <div class="flex min-w-0 items-center gap-1">
        <span class="min-w-0 flex-1 truncate font-mono text-primary">{{ link }}</span>
        <CopyButton :value="link" />
      </div>
    </div>
  </div>
</template>
