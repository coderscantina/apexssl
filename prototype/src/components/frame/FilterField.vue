<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import { Input } from '~/components/ui/input'

import Kbd from './Kbd.vue'

/** The page's filter field, with the "/" key hint inside. */
defineProps<{ placeholder: string }>()
</script>

<template>
  <div class="relative w-full max-w-sm min-w-0 flex-1 basis-60">
    <Icon
      name="lucide:search"
      size="15"
      class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-muted"
    />
    <Input
      :placeholder="placeholder"
      :aria-label="placeholder"
      class="h-9 pr-9 pl-9 text-sm shadow-none"
    />
    <span class="pointer-events-none absolute top-1/2 right-2 -translate-y-1/2"><Kbd>/</Kbd></span>
  </div>
</template>
