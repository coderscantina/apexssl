<script setup lang="ts">
/** The ApexSSL mark: the shield with the apex, on the accent. `large` for the sign-in pages. */
defineProps<{ large?: boolean }>()
</script>

<template>
  <span
    :class="large ? 'size-16' : 'size-10'"
    class="grid shrink-0 place-items-center rounded-control bg-accent text-accent-foreground"
    aria-hidden="true"
  >
    <svg :class="large ? 'size-11' : 'size-7'" viewBox="32 32 448 448" fill="currentColor">
      <path d="M263.65 35.93Q343.24 76.8 429.16 83.24L444.65 84.4L444.65 253.99Q444.65 330.77 389.45 390.9Q344.34 440.04 262.9 476.88L256 480L249.1 476.88Q167.66 440.04 122.55 390.9Q67.35 330.77 67.35 253.99L67.35 84.4L82.84 83.24Q168.76 76.8 248.35 35.93L256 32ZM256 69.57Q181.1 106.45 100.83 115.21L100.83 253.99Q100.83 370.49 256 443.19Q411.17 370.49 411.17 253.99L411.17 115.21Q330.9 106.45 256 69.57Z" />
      <path d="M256 108.87L366.45 306.11Q357.1 326.75 339.94 345.58L306.15 285.25L205.85 285.25L172.06 345.58Q154.9 326.75 145.55 306.11ZM256 195.69L224.6 251.76L256 238.36L287.4 251.76Z" />
    </svg>
  </span>
</template>
