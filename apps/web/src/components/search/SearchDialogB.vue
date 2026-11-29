<script setup lang="ts">
import { ListboxContent, ListboxFilter, ListboxItem, ListboxRoot } from 'reka-ui'

import Icon from '@/components/Icon.vue'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog'
import { kindIcons, searchKinds, useSearch, useSearchGo } from '@/composables/useSearch'
import { cn } from '@/lib/utils'
import { useI18n } from '@/plugins/i18n'

/**
 * Search, variant B: one ranked list, best match first whatever its kind, in large two-line rows
 * with the kind as a word on the right.
 */
const open = defineModel<boolean>('open', { required: true })
const { t } = useI18n()
const query = ref('')
const { hits } = useSearch(query, open)
const go = useSearchGo()
watch(open, (isOpen) => isOpen || (query.value = ''))

const SHOWN = 8
const ranked = computed(() =>
  hits.value
    .toSorted(
      (a, b) =>
        a.rank - b.rank || searchKinds.indexOf(a.kind) - searchKinds.indexOf(b.kind) || a.title.localeCompare(b.title)
    )
    .slice(0, SHOWN)
)

function pick(value: unknown) {
  const hit = hits.value.find(({ key }) => key === value)
  if (!hit) return
  open.value = false
  void go(hit)
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent
      :scroll-body="false"
      class="top-[12vh] max-h-[76vh] translate-y-0 gap-0 overflow-hidden p-0 max-sm:top-0 max-sm:max-h-dvh max-sm:px-0 sm:max-w-3xl"
    >
      <DialogTitle class="sr-only">{{ t('search.open') }}</DialogTitle>
      <DialogDescription class="sr-only">{{ t('search.placeholder') }}</DialogDescription>
      <ListboxRoot
        highlight-on-hover
        class="flex min-h-0 flex-col"
        @update:model-value="pick"
      >
        <div class="px-6 pt-6 pb-3 max-sm:px-4">
          <ListboxFilter
            v-model="query"
            auto-focus
            :placeholder="t('search.placeholder')"
            :aria-label="t('search.open')"
            class="h-14 w-full bg-transparent pr-10 font-heading text-[2rem] font-extrabold tracking-tight outline-none placeholder:font-sans placeholder:text-xl placeholder:font-normal placeholder:tracking-normal placeholder:text-muted"
          />
        </div>
        <ListboxContent class="min-h-0 flex-1 overflow-y-auto px-3 pb-3">
          <ListboxItem
            v-for="hit in ranked"
            :key="hit.key"
            :value="hit.key"
            class="flex cursor-pointer items-center gap-4 rounded-control px-4 py-3 outline-none select-none data-[highlighted]:bg-fill"
          >
            <span class="grid size-10 shrink-0 place-items-center rounded-lg bg-fill-strong text-primary">
              <Icon
                :name="kindIcons[hit.kind]"
                size="20"
              />
            </span>
            <span class="min-w-0 flex-1">
              <span :class="cn('block truncate text-lg leading-snug', hit.mono ? 'font-mono' : 'font-semibold')">
                {{ hit.title }}
              </span>
              <span
                v-if="hit.detail"
                class="block truncate text-muted"
              >
                {{ hit.detail }}
              </span>
            </span>
            <span class="shrink-0 text-muted">{{ t(`search.kinds.${hit.kind}`) }}</span>
          </ListboxItem>
          <p
            v-if="ranked.length === 0"
            class="px-4 py-10 text-center text-muted"
          >
            {{ t('search.empty', { q: query.trim() }) }}
          </p>
        </ListboxContent>
      </ListboxRoot>
    </DialogContent>
  </Dialog>
</template>
