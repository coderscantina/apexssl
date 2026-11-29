<script setup lang="ts">
import type { HTMLAttributes } from 'vue'

import Icon from '@/components/Icon.vue'
import { cn } from '@/lib/utils'

/** A problem in one sentence, flat: an 8% tint with a 30% hairline of the problem tone. */
const props = defineProps<{ message: string; class?: HTMLAttributes['class'] }>()
</script>

<template>
  <p
    role="alert"
    :class="
      cn(
        'flex items-start gap-3 rounded-control border border-problem-text/30 bg-problem-tint px-4 py-3 text-primary',
        props.class
      )
    "
  >
    <Icon
      name="lucide:triangle-alert"
      size="20"
      class="mt-px shrink-0 text-problem-text"
    />
    <span>{{ message }}</span>
  </p>
</template>
