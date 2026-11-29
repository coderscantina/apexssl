<script setup lang="ts">
import { useVModel } from '@vueuse/core'
import type { HTMLAttributes } from 'vue'

import { cn } from '@/lib/utils'

const props = defineProps<{
  class?: HTMLAttributes['class']
  defaultValue?: string | number | null
  modelValue?: string | number | null
  autoSize?: boolean | number
}>()

const emits = defineEmits<{
  (e: 'update:modelValue', payload: string | number): void
}>()

const textareaRef = ref<HTMLTextAreaElement | null>(null)

const modelValue = useVModel(props, 'modelValue', emits, {
  passive: true,
  defaultValue: props.defaultValue,
})
const resizeTextarea = () => {
  if (props.autoSize && textareaRef.value) {
    textareaRef.value.style.height = 'auto'
    const maxHeight =
      typeof props.autoSize === 'number'
        ? Math.min(textareaRef.value.scrollHeight, props.autoSize)
        : textareaRef.value.scrollHeight

    textareaRef.value.style.height = `${maxHeight}px`
  }
}

onMounted(() => nextTick(resizeTextarea))

watch([() => modelValue.value, () => props.autoSize], () => {
  nextTick(resizeTextarea)
})
</script>

<template>
  <textarea
    ref="textareaRef"
    v-model="modelValue"
    :class="
      cn(
        'flex min-h-24 w-full rounded-control border border-hairline bg-surface px-4 py-3 text-sm text-primary placeholder:text-muted aria-invalid:border-problem-text focus-visible:border-ring focus-visible:outline-none disabled:text-primary disabled:opacity-50',
        props.class
      )
    "
  />
</template>
