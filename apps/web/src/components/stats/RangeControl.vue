<script setup lang="ts">
import { segmentedItem, segmentedTrack } from '@/components/ui/segmented'
import { type RangeDays, ranges } from '@/composables/useDomainStats'
import { useI18n } from '@/plugins/i18n'

/** The Stats page's time range: the last 7, 30 or 90 days. */
const model = defineModel<RangeDays>({ required: true })
const { t } = useI18n()
</script>

<template>
  <div
    role="radiogroup"
    :aria-label="t('stats.range')"
    :class="segmentedTrack"
  >
    <button
      v-for="option in ranges"
      :key="option"
      type="button"
      role="radio"
      :aria-checked="model === option"
      :class="segmentedItem({ size: 'md' })"
      @click="model = option"
    >
      {{ t('stats.days', { count: option }) }}
    </button>
  </div>
</template>
