<script setup lang="ts">
import type { HTMLAttributes } from 'vue'

import { cn } from '~/lib/utils'

/**
 * The round 3 button. `accent` is the one action a screen leads with, `raised` the rest, and
 * `on-accent` / `on-problem` sit on a colored block, inverting it so the label keeps its contrast.
 */
const props = withDefaults(
  defineProps<{
    tone?: 'accent' | 'raised' | 'on-accent' | 'on-problem' | 'ghost'
    size?: 'md' | 'lg'
    class?: HTMLAttributes['class']
  }>(),
  { tone: 'raised', size: 'md' }
)

const tones = {
  accent: 'bg-b-accent text-b-on-accent hover:bg-b-accent/88',
  raised: 'bg-b-raised text-b-ink hover:bg-b-line',
  'on-accent': 'bg-b-on-accent text-b-accent hover:bg-b-on-accent/88',
  'on-problem': 'bg-b-on-problem text-b-problem hover:bg-b-on-problem/88',
  ghost: 'text-b-ink hover:bg-b-raised',
} as const

const sizes = {
  md: 'h-12 px-5 text-body',
  lg: 'h-16 px-7 text-[1.1875rem]',
} as const
</script>

<template>
  <button
    type="button"
    :class="
      cn(
        'inline-flex shrink-0 cursor-pointer items-center justify-center gap-2.5 rounded-field font-semibold whitespace-nowrap transition-colors select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-b-ink motion-safe:duration-100 [&_svg]:size-5 [&_svg]:shrink-0',
        tones[props.tone],
        sizes[props.size],
        props.class
      )
    "
  >
    <slot />
  </button>
</template>
