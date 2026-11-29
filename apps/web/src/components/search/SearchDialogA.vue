<script setup lang="ts">
import { ListboxContent, ListboxFilter, ListboxGroup, ListboxGroupLabel, ListboxItem, ListboxRoot } from 'reka-ui'

import Icon from '@/components/Icon.vue'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog'
import { kindIcons, searchKinds, useSearch, useSearchGo } from '@/composables/useSearch'
import { cn } from '@/lib/utils'
import { useI18n } from '@/plugins/i18n'

/** Search, variant A: results grouped by kind under a heading each, one line per result. */
const open = defineModel<boolean>('open', { required: true })
const { t } = useI18n()
const query = ref('')
const { hits } = useSearch(query, open)
const go = useSearchGo()
watch(open, (isOpen) => isOpen || (query.value = ''))

const PER_GROUP = 3
const groups = computed(() =>
  searchKinds
    .map((kind) => ({
      kind,
      hits: hits.value
        .filter((hit) => hit.kind === kind)
        .toSorted((a, b) => a.rank - b.rank || a.title.localeCompare(b.title))
        .slice(0, PER_GROUP),
    }))
    .filter((group) => group.hits.length > 0)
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
      class="top-[10vh] max-h-[80vh] translate-y-0 gap-0 overflow-hidden p-0 max-sm:top-0 max-sm:max-h-dvh max-sm:px-0 sm:max-w-2xl"
    >
      <DialogTitle class="sr-only">{{ t('search.open') }}</DialogTitle>
      <DialogDescription class="sr-only">{{ t('search.placeholder') }}</DialogDescription>
      <ListboxRoot
        highlight-on-hover
        class="flex min-h-0 flex-col"
        @update:model-value="pick"
      >
        <div class="relative border-b border-hairline">
          <Icon
            name="lucide:search"
            size="22"
            class="pointer-events-none absolute top-1/2 left-5 -translate-y-1/2 text-muted"
          />
          <ListboxFilter
            v-model="query"
            auto-focus
            :placeholder="t('search.placeholder')"
            :aria-label="t('search.open')"
            class="h-16 w-full bg-transparent pr-14 pl-14 text-lg outline-none placeholder:text-muted"
          />
        </div>
        <ListboxContent class="min-h-0 flex-1 overflow-y-auto p-2">
          <ListboxGroup
            v-for="group in groups"
            :key="group.kind"
            class="not-first:mt-2"
          >
            <ListboxGroupLabel class="px-3 pt-2 pb-1 text-sm font-semibold text-muted select-none">
              {{ t(`search.groups.${group.kind}`) }}
            </ListboxGroupLabel>
            <ListboxItem
              v-for="hit in group.hits"
              :key="hit.key"
              :value="hit.key"
              class="flex h-11 cursor-pointer items-center gap-3 rounded-lg px-3 outline-none select-none data-[highlighted]:bg-fill"
            >
              <Icon
                :name="kindIcons[hit.kind]"
                class="shrink-0 text-muted"
              />
              <span :class="cn('min-w-0 shrink truncate', hit.mono ? 'font-mono' : 'font-semibold')">{{ hit.title }}</span>
              <span
                v-if="hit.detail"
                class="ml-auto min-w-0 shrink-[2] truncate pl-3 text-muted"
              >
                {{ hit.detail }}
              </span>
            </ListboxItem>
          </ListboxGroup>
          <p
            v-if="groups.length === 0"
            class="px-3 py-10 text-center text-muted"
          >
            {{ t('search.empty', { q: query.trim() }) }}
          </p>
        </ListboxContent>
      </ListboxRoot>
    </DialogContent>
  </Dialog>
</template>
