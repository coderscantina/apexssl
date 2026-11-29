<script setup lang="ts">
const route = useRoute()

// Round 2 routes switch the whole document, portals included, to the monochrome look.
watchEffect(() => {
  const look = route.meta.look
  if (typeof look === 'string') document.documentElement.dataset.look = look
  else delete document.documentElement.dataset.look
})
</script>

<template>
  <RouterView />
</template>
