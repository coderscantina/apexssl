<script setup lang="ts">
/** The live recheck line: a pulsing accent dot while waiting, the time of the last check, a manual check. */
defineProps<{ next?: number }>()
</script>

<template>
  <div class="flex min-h-11 items-center gap-3 rounded-control bg-fill px-3.5 text-sm select-none">
    <span class="relative grid size-3 shrink-0 place-items-center">
      <span class="absolute size-3 rounded-full bg-accent-text/35 motion-safe:animate-ping" />
      <span class="size-2 rounded-full bg-accent-text" />
    </span>
    <span class="min-w-0 flex-1 truncate text-foreground">
      Checking again in <span class="tabular-nums">{{ next ?? 8 }}</span> s
      <span class="text-muted">· last check 14:02:31</span>
    </span>
    <button
      type="button"
      class="h-7 shrink-0 cursor-pointer rounded-md px-2.5 text-xs font-medium text-primary transition-colors hover:bg-fill-strong"
    >
      Check now
    </button>
  </div>
</template>
