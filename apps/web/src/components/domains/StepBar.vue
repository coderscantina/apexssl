<script setup lang="ts">
import Icon from '@/components/Icon.vue'
import { useI18n } from '@/plugins/i18n'

/** The three named onboarding steps. Steps before `current` are done, the current one is bold. */
defineProps<{ current: 0 | 1 | 2 }>()

const { t } = useI18n()
const steps = ['steps.add', 'steps.dns', 'steps.certificate'] as const
</script>

<template>
  <ol
    class="grid grid-cols-3 gap-2 select-none"
    :aria-label="t('steps.label')"
  >
    <li
      v-for="(step, index) in steps"
      :key="step"
      :aria-current="index === current ? 'step' : undefined"
    >
      <span
        class="block h-1.5 rounded-full"
        :class="index <= current ? 'bg-accent' : 'bg-fill'"
      />
      <span
        class="mt-2.5 flex items-center gap-1.5 text-sm max-sm:text-xs"
        :class="index === current ? 'font-semibold text-primary' : 'text-muted'"
      >
        <Icon
          v-if="index < current"
          name="lucide:check"
          size="15"
          class="shrink-0"
        />
        {{ t(step) }}
      </span>
    </li>
  </ol>
</template>
