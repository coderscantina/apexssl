<script setup lang="ts">
import type { HTMLAttributes } from 'vue'

import { cn } from '@/lib/utils'

const props = defineProps<{
  class?: HTMLAttributes['class']
}>()
</script>

<template>
  <tr
    role="row"
    :class="
      cn(
        'border-b border-b-hairline transition-colors duration-150 last:border-b-0 hover:bg-fill/50 data-[state=selected]:bg-fill',
        props.class
      )
    "
  >
    <slot />
  </tr>
</template>
