<script setup lang="ts">
import type { Segment } from '@/lib/sentence'

/**
 * A sentence from `withCode`: text runs as they are, paths and URLs in mono and selectable. Code
 * runs take the strongest ink unless `inherit`, for a sentence on a color block.
 */
defineProps<{ segments: Segment[]; tag?: string; inherit?: boolean }>()

/**
 * A long URL wraps after a slash where it can, never right after a leading one, and anywhere
 * only when a part is too long.
 */
const parts = (text: string) => text.split(/(?<=^.{2,}\/)/)
</script>

<template>
  <component :is="tag ?? 'p'">
    <template
      v-for="(segment, index) in segments"
      :key="index"
    >
      <code
        v-if="segment.code"
        class="font-mono [overflow-wrap:anywhere] select-text"
        :class="inherit ? undefined : 'text-primary'"
        ><template
          v-for="(part, at) in parts(segment.text)"
          :key="at"
          ><wbr v-if="at > 0" />{{ part }}</template
        ></code
      >
      <template v-else>{{ segment.text }}</template>
    </template>
  </component>
</template>
