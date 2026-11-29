<script setup lang="ts">
import Brand from '~/components/app/Brand.vue'
import GuestLayout from '~/components/app/GuestLayout.vue'
import InviteForm from '~/components/blocks/InviteForm.vue'
</script>

<template>
  <GuestLayout>
    <div class="flex min-h-svh flex-col items-center justify-center px-4 py-10">
      <Brand class="mb-6" />
      <div class="w-full max-w-[420px] rounded-panel border border-hairline bg-card px-8 py-8 max-sm:px-5">
        <InviteForm />
      </div>
      <p class="mt-5 text-sm text-muted select-none">This invite expires in 6 days.</p>
    </div>
  </GuestLayout>
</template>
