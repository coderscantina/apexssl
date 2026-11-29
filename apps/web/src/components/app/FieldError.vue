<script setup lang="ts">
/** A refusal shown on the field it is about, in plain words. */
defineProps<{ message: string | null; id?: string }>()
</script>

<template>
  <p
    v-if="message"
    :id="id"
    role="alert"
    class="mt-2 text-problem-text"
  >
    {{ message }}
  </p>
</template>
