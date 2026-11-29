<script setup lang="ts">
import { useAppearance } from '@/composables/useAppearance'
import { useSession } from '@/composables/useSession'
import AppLayout from '@/layouts/AppLayout.vue'
import BareLayout from '@/layouts/BareLayout.vue'
import { guard } from '@/lib/guard'

const { setTheme, setAccent } = useAppearance()
const { user } = useSession()

/** Nothing renders before the first navigation resolves, so a bare page never flashes the frame. */
const route = useRoute()
const router = useRouter()

watch(user, (account, before) => {
  // The account's appearance wins over this browser's, so every browser looks the same.
  if (account) {
    setTheme(account.theme)
    setAccent(account.accent)
  }
  // Signed out here or in another tab, or the session ran out: leave the page it can't use.
  if (!account && before) {
    const next = guard(route, null)
    if (next !== true) void router.replace(next)
  }
}, { immediate: true })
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
