<script setup lang="ts">
/** A key hint. Sans, not mono: it names a key, it is not code. */
</script>

<template>
  <kbd class="inline-grid h-[18px] min-w-[18px] place-items-center rounded-[5px] border border-hairline bg-fill px-1 font-sans text-2xs font-medium text-muted">
    <slot />
  </kbd>
</template>
