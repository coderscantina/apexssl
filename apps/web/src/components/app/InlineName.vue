<script setup lang="ts">
import { Input } from '@/components/ui/input'

/**
 * A name that renames in place: double-click or F2 (or `editing` from outside) opens the field,
 * Enter or leaving it saves, Escape cancels. Emits only a changed, non-empty name.
 */
const props = defineProps<{ name: string; label: string }>()
const emit = defineEmits<{ rename: [name: string] }>()
const editing = defineModel<boolean>('editing', { default: false })

const draft = ref('')
const field = ref<InstanceType<typeof Input> | null>(null)

watch(editing, async (open) => {
  if (!open) return
  draft.value = props.name
  await nextTick()
  field.value?.focus()
  field.value?.select()
})

function save() {
  if (!editing.value) return
  editing.value = false
  const next = draft.value.trim()
  if (next && next !== props.name) emit('rename', next)
}
</script>

<template>
  <Input
    v-if="editing"
    ref="field"
    v-model="draft"
    maxlength="64"
    :aria-label="label"
    class="h-10 max-w-80 text-lg font-semibold"
    @keydown.enter.prevent="save"
    @keydown.esc.prevent="editing = false"
    @blur="save"
  />
  <button
    v-else
    type="button"
    class="max-w-full cursor-text truncate rounded-sm text-left text-xl leading-tight font-semibold select-text"
    @dblclick="editing = true"
    @keydown.f2.prevent="editing = true"
  >
    {{ name }}
  </button>
</template>
