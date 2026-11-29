<script setup lang="ts">
import { useAppearance } from '@/composables/useAppearance'
import AppLayout from '@/layouts/AppLayout.vue'
import BareLayout from '@/layouts/BareLayout.vue'

useAppearance()

/** Nothing renders before the first navigation resolves, so a bare page never flashes the frame. */
const route = useRoute()
</script>

<template>
  <component
    :is="route.meta.bare ? BareLayout : AppLayout"
    v-if="route.matched.length > 0"
  >
    <RouterView v-slot="{ Component }">
      <div
        :key="route.path"
        class="motion-safe:animate-view-in"
      >
        <component :is="Component" />
      </div>
    </RouterView>
  </component>
</template>
