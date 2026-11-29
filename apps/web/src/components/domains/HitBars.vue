<script setup lang="ts">
import { useI18n } from '@/plugins/i18n'

/** 30 days of visits as bars, oldest first, today in the accent. No visits at all is a faint line. */
const props = defineProps<{ days: number[] }>()

const { t } = useI18n()
const total = computed(() => props.days.reduce((sum, day) => sum + day, 0))
const max = computed(() => Math.max(1, ...props.days))
</script>

<template>
  <div
    role="img"
    :aria-label="t('domains.bars', { total: total.toLocaleString('en') })"
    class="flex h-9 w-37 items-end gap-0.5"
  >
    <template v-if="total > 0">
      <span
        v-for="(day, index) in days"
        :key="index"
        class="min-h-0.5 flex-1 rounded-[1px]"
        :class="index === days.length - 1 ? 'bg-accent' : 'bg-muted/55'"
        :style="{ height: `${Math.max(6, (day / max) * 100)}%` }"
      />
    </template>
    <span
      v-else
      class="w-full border-b border-dashed border-faint"
    />
  </div>
</template>
