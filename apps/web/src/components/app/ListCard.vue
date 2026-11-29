<script setup lang="ts">
import type { HTMLAttributes } from 'vue'

import { cn } from '@/lib/utils'

/** Large rows in one card, split by hairlines: people, passkeys, tokens. */
const props = defineProps<{ class?: HTMLAttributes['class']; label?: string }>()
</script>

<template>
  <ul
    :aria-label="label"
    :class="cn('divide-y divide-hairline overflow-hidden rounded-panel border border-hairline bg-card', props.class)"
  >
    <slot />
  </ul>
</template>
