<script setup lang="ts">
import { segmentedItem, segmentedTrack } from '@/components/ui/segmented'
import { useSession } from '@/composables/useSession'
import type { SubPage } from '@/lib/navigation'
import { type MessageKey, useI18n } from '@/plugins/i18n'

/** Links between the pages of one section, in the segmented look. Admin pages show to admins only. */
const props = defineProps<{ label: MessageKey; pages: readonly SubPage[] }>()
const { t } = useI18n()
const route = useRoute()
const { isAdmin } = useSession()
const shown = computed(() => props.pages.filter((page) => !page.admin || isAdmin.value))
</script>

<template>
  <nav
    :aria-label="t(label)"
    :class="segmentedTrack"
  >
    <RouterLink
      v-for="page in shown"
      :key="page.route"
      :to="{ name: page.route }"
      :aria-current="route.name === page.route ? 'page' : undefined"
      :data-state="route.name === page.route ? 'active' : undefined"
      :class="segmentedItem({ size: 'md' })"
    >
      {{ t(page.label) }}
    </RouterLink>
  </nav>
</template>
