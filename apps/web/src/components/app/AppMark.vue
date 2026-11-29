<script setup lang="ts">
/** The ApexSSL mark: the apex over a baseline, on the accent. `large` for the sign-in pages. */
defineProps<{ large?: boolean }>()
</script>

<template>
  <span
    :class="large ? 'size-16' : 'size-10'"
    class="grid shrink-0 place-items-center rounded-control bg-accent text-accent-foreground"
    aria-hidden="true"
  >
    <svg
      :class="large ? 'size-9' : 'size-6'"
      viewBox="0 0 32 32"
      fill="none"
      stroke="currentColor"
      stroke-width="3.5"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path d="M7 21 16 6l9 15M8 27h16" />
    </svg>
  </span>
</template>
