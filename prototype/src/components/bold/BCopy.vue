<script setup lang="ts">
import Icon from '~/components/Icon.vue'

/** A big copy button with its word, for values people paste elsewhere. The width holds when it flips to "Copied". */
const props = defineProps<{ value: string; tone?: 'raised' | 'accent' }>()
const copied = ref(false)
const copy = async () => {
  try {
    await navigator.clipboard.writeText(props.value)
  } catch {
    // Nothing to report in the prototype.
  }
  copied.value = true
  setTimeout(() => (copied.value = false), 1500)
}
</script>

<template>
  <button
    type="button"
    class="inline-flex h-12 w-[7.5rem] shrink-0 cursor-pointer items-center justify-center gap-2 rounded-field font-semibold transition-colors select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-b-ink motion-safe:duration-100"
    :class="tone === 'accent' ? 'bg-b-accent text-b-on-accent hover:bg-b-accent/88' : 'bg-b-raised text-b-ink hover:bg-b-line'"
    :aria-label="`Copy ${value}`"
    @click="copy"
  >
    <Icon
      :name="copied ? 'lucide:check' : 'lucide:copy'"
      size="18"
    />
    {{ copied ? 'Copied' : 'Copy' }}
  </button>
</template>
