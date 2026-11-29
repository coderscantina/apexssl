<script setup lang="ts">
import { me } from '~/data/mock'
import { initials } from '~/lib/utils'
</script>

<template>
  <button
    type="button"
    class="grid size-shell-control shrink-0 cursor-pointer place-items-center rounded-full bg-fill text-[0.8125rem] font-semibold text-secondary-foreground transition-colors hover:bg-fill-strong"
    :aria-label="`Account, ${me.name}`"
  >
    {{ initials(me.name) }}
  </button>
</template>
