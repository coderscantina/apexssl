<script setup lang="ts">
import { useClipboard } from '@vueuse/core'

import Icon from '@/components/Icon.vue'
import { Button, type ButtonVariants } from '@/components/ui/button'
import { useI18n } from '@/plugins/i18n'

/** Copies `value` and says so for two seconds. */
const props = withDefaults(defineProps<{ value: string; variant?: ButtonVariants['variant'] }>(), {
  variant: 'default',
})

const { t } = useI18n()
const { copy, copied } = useClipboard({ copiedDuring: 2000, legacy: true })
</script>

<template>
  <Button
    type="button"
    :variant="props.variant"
    @click="copy(props.value)"
  >
    <Icon :name="copied ? 'lucide:check' : 'lucide:copy'" />
    <span class="min-w-[3.75rem] text-left">{{ copied ? t('actions.copied') : t('actions.copy') }}</span>
  </Button>
</template>
