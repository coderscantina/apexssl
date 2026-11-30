<script setup lang="ts" generic="R extends Role">
import { RadioGroupItem, RadioGroupRoot } from 'reka-ui'

import Icon from '@/components/Icon.vue'
import type { Role } from '@/generated'
import { useI18n } from '@/plugins/i18n'

/** Large role choices, each with one sentence on what it allows. The chosen one takes the accent. */
defineProps<{ roles: readonly R[]; label: string }>()
const model = defineModel<R>({ required: true })
const { t } = useI18n()
</script>

<template>
  <RadioGroupRoot
    v-model="model"
    :aria-label="label"
    class="flex flex-col gap-2.5"
  >
    <RadioGroupItem
      v-for="role in roles"
      :key="role"
      :value="role"
      class="flex cursor-pointer items-start gap-4 rounded-panel px-5 py-4 text-left transition-colors select-none data-[state=checked]:bg-accent data-[state=checked]:text-accent-foreground data-[state=unchecked]:bg-fill data-[state=unchecked]:hover:bg-fill-strong motion-safe:duration-100"
    >
      <span
        class="mt-0.5 grid size-7 shrink-0 place-items-center rounded-full border-2"
        :class="model === role ? 'border-accent-foreground bg-accent-foreground text-accent' : 'border-muted'"
      >
        <Icon
          v-if="model === role"
          name="lucide:check"
          size="16"
        />
      </span>
      <span class="min-w-0">
        <span class="block text-title font-bold">{{ t(`roles.${role}`) }}</span>
        <span class="mt-1 block text-base">{{ t(`roles.can.${role}`) }}</span>
      </span>
    </RadioGroupItem>
  </RadioGroupRoot>
</template>
