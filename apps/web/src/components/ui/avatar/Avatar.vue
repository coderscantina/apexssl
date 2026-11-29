<script setup lang="ts">
import type { HTMLAttributes } from 'vue'

import { cn, initials } from '@/lib/utils'

import type { AvatarVariants } from './variants'
import { avatarVariants } from './variants'

/** A person: their picture, else their initials. The default slot replaces both. */
const props = defineProps<{
  name?: string
  src?: string | null
  size?: AvatarVariants['size']
  class?: HTMLAttributes['class']
}>()
</script>

<template>
  <span :class="cn(avatarVariants({ size }), props.class)">
    <slot>
      <img
        v-if="props.src"
        :src="props.src"
        :alt="props.name ?? ''"
        loading="lazy"
        class="size-full object-cover"
      />
      <template v-else>{{ initials(props.name ?? '') }}</template>
    </slot>
  </span>
</template>
