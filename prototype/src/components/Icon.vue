<script lang="ts">
import { addCollection, Icon as IconifyIcon } from '@iconify/vue/offline'

import { lucide } from '~/lib/icons'

addCollection(lucide)
</script>

<script setup lang="ts">
import type { HTMLAttributes } from 'vue'

import type { IconName } from '~/lib/icons'

/** A Lucide icon by its typed name, copied from V1Per's `components/Icon.vue`. */
const props = defineProps<{
  name?: IconName | null
  size?: string | number
  class?: HTMLAttributes['class']
}>()

const iconSize = computed(() => {
  if (!props.size) return '1rem'
  return typeof props.size === 'number' ? `${props.size}px` : props.size
})
</script>

<template>
  <IconifyIcon
    v-if="name"
    :icon="name"
    :width="iconSize"
    :height="iconSize"
    :class="props.class"
  />
</template>
