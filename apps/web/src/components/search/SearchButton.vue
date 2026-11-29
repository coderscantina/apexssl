<script setup lang="ts">
import { useEventListener } from '@vueuse/core'

import Icon from '@/components/Icon.vue'
import SearchDialog from '@/components/search/SearchDialog.vue'
import { Button } from '@/components/ui/button'
import { useI18n } from '@/plugins/i18n'

/** The top bar's search: a button, and Cmd+K or Ctrl+K anywhere in the app. */
const { t } = useI18n()
const open = ref(false)

useEventListener(window, 'keydown', (event: KeyboardEvent) => {
  if (event.key.toLowerCase() !== 'k' || !(event.metaKey || event.ctrlKey) || event.altKey || event.shiftKey) return
  event.preventDefault()
  open.value = !open.value
})
</script>

<template>
  <Button
    variant="ghost"
    size="icon"
    :aria-label="t('search.shortcut')"
    :title="t('search.shortcut')"
    data-testid="search-open"
    @click="open = true"
  >
    <Icon
      name="lucide:search"
      size="22"
    />
  </Button>
  <SearchDialog v-model:open="open" />
</template>
