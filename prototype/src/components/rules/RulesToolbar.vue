<script setup lang="ts">
import Icon from '~/components/Icon.vue'
import { Input } from '~/components/ui/input'
import { segmentedItem, segmentedTrack } from '~/components/ui/segmented'
import { ruleCounts, rules } from '~/data/mock'

const filters = [
  { label: 'All', count: rules.length, on: true },
  { label: 'Exact', count: ruleCounts.exact },
  { label: 'Prefix', count: ruleCounts.prefix },
  { label: 'Regex', count: ruleCounts.regex },
]
</script>

<template>
  <div class="flex flex-wrap items-center gap-3">
    <div class="relative w-full max-w-80 min-w-56 flex-1">
      <Icon
        name="lucide:search"
        class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-muted"
      />
      <Input
        placeholder="Search paths and targets"
        class="h-9 pl-9 text-sm"
        aria-label="Search rules"
      />
    </div>
    <div
      :class="segmentedTrack"
      role="radiogroup"
      aria-label="Rule type"
    >
      <button
        v-for="f in filters"
        :key="f.label"
        type="button"
        role="radio"
        :aria-checked="f.on ? 'true' : 'false'"
        :class="segmentedItem({ size: 'md' })"
      >
        {{ f.label }} <span class="text-muted tabular-nums">{{ f.count }}</span>
      </button>
    </div>
    <slot />
  </div>
</template>
