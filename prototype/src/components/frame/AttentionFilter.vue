<script setup lang="ts">
import { segmentedItem, segmentedTrack } from '~/components/ui/segmented'

/** All or only the domains that need the user. Shown with "All" picked. */
defineProps<{ total: number; attention: number }>()
</script>

<template>
  <div
    :class="segmentedTrack"
    role="radiogroup"
    aria-label="Show"
  >
    <button
      type="button"
      role="radio"
      aria-checked="true"
      :class="segmentedItem({ size: 'md' })"
    >
      All <span class="text-muted tabular-nums">{{ total }}</span>
    </button>
    <button
      type="button"
      role="radio"
      aria-checked="false"
      :class="segmentedItem({ size: 'md' })"
    >
      <span
        class="size-2 rounded-full bg-status-pending"
        aria-hidden="true"
      />
      Needs attention <span class="tabular-nums">{{ attention }}</span>
    </button>
  </div>
</template>
