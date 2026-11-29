<script setup lang="ts">
import AppHeader from '@/components/app/AppHeader.vue'
</script>

<template>
  <div class="flex min-h-svh flex-col">
    <AppHeader />
    <main class="mx-auto w-full max-w-page flex-1 px-4 pt-6 pb-20 sm:px-8">
      <slot />
    </main>
  </div>
</template>
