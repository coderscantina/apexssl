<script setup lang="ts">
import type { HTMLAttributes } from 'vue'

import { cn } from '@/lib/utils'

/** One row of a `ListCard`. Wraps on a phone, so controls drop below the text instead of clipping. */
const props = defineProps<{ class?: HTMLAttributes['class'] }>()
</script>

<template>
  <li :class="cn('flex flex-wrap items-center gap-x-5 gap-y-3 px-5 py-5 sm:px-7', props.class)">
    <slot />
  </li>
</template>
