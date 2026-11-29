<script setup lang="ts">
import Icon from '~/components/Icon.vue'

/** Copies `value`; the check holds for 1.5s. Same size in both states, so nothing shifts. */
const props = defineProps<{ value: string; label?: string }>()
const copied = ref(false)
const copy = async () => {
  try {
    await navigator.clipboard.writeText(props.value)
  } catch {
    // The prototype has nothing to report here.
  }
  copied.value = true
  setTimeout(() => (copied.value = false), 1500)
}
</script>

<template>
  <button
    type="button"
    class="grid size-7 shrink-0 cursor-pointer place-items-center rounded-md text-muted transition-colors hover:bg-fill-strong hover:text-primary"
    :aria-label="label ?? `Copy ${value}`"
    @click="copy"
  >
    <Icon
      :name="copied ? 'lucide:check' : 'lucide:copy'"
      size="15"
    />
  </button>
</template>
