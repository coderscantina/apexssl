<script setup lang="ts">
import { ListboxContent, ListboxFilter, ListboxItem, ListboxRoot } from 'reka-ui'

import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { ALL_PROJECTS, useProjectPicker } from '@/composables/useProjectPicker'
import { useI18n } from '@/plugins/i18n'

/**
 * Which project the screens show, variant A: one line per project with a short meta, a filter
 * from five projects up. Admins also get "All projects" and a way to manage them.
 */
const { t, tc } = useI18n()
const { open, query, isAdmin, project, picked, searchable, showAll, shown, pick, domainTotal, domainsOf } =
  useProjectPicker()
const row =
  'flex h-11 cursor-pointer items-center gap-3 rounded-lg px-3 text-base outline-none select-none data-[highlighted]:bg-fill data-[state=checked]:font-semibold'
</script>

<template>
  <Popover v-model:open="open">
    <PopoverTrigger as-child>
      <Button
        variant="ghost"
        class="min-w-0 shrink px-3"
        data-testid="project-picker"
      >
        <span class="truncate">{{ project?.name ?? (isAdmin ? t('projects.all') : t('projects.none')) }}</span>
        <Icon
          name="lucide:chevron-down"
          class="text-muted"
        />
      </Button>
    </PopoverTrigger>
    <PopoverContent
      align="end"
      :collision-padding="16"
      class="max-h-none w-80 p-2 max-sm:w-[calc(100vw-2rem)]"
      data-testid="project-picker-menu"
    >
      <ListboxRoot
        :model-value="picked"
        highlight-on-hover
        :aria-label="t('projects.label')"
        @update:model-value="pick"
      >
        <div
          v-if="searchable"
          class="relative mb-1"
        >
          <Icon
            name="lucide:search"
            size="18"
            class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-muted"
          />
          <ListboxFilter
            v-model="query"
            auto-focus
            :placeholder="t('picker.find')"
            :aria-label="t('picker.find')"
            class="h-11 w-full rounded-lg bg-fill pr-3 pl-10 text-base outline-none placeholder:text-muted focus-visible:ring-1 focus-visible:ring-ring"
          />
        </div>
        <ListboxContent class="max-h-[min(30rem,calc(100dvh-14rem))] overflow-y-auto">
          <ListboxItem
            v-if="showAll"
            :value="ALL_PROJECTS"
            :class="row"
          >
            <Icon
              name="lucide:check"
              class="shrink-0"
              :class="picked === ALL_PROJECTS ? 'text-primary' : 'invisible'"
            />
            <span class="min-w-0 flex-1 truncate">{{ t('projects.all') }}</span>
            <span class="text-sm font-normal text-muted tabular-nums">{{ tc('projects.domains', domainTotal) }}</span>
          </ListboxItem>
          <ListboxItem
            v-for="item in shown"
            :key="item.id"
            :value="item.id"
            :class="row"
          >
            <Icon
              name="lucide:check"
              class="shrink-0"
              :class="picked === item.id ? 'text-primary' : 'invisible'"
            />
            <span class="min-w-0 flex-1 truncate">{{ item.name }}</span>
            <span class="text-sm font-normal text-muted tabular-nums">
              {{ isAdmin ? tc('projects.domains', domainsOf(item.id).length) : t(`roles.${item.role}`) }}
            </span>
          </ListboxItem>
        </ListboxContent>
        <p
          v-if="shown.length === 0 && !showAll"
          class="px-3 py-3 text-muted"
        >
          {{ query ? t('picker.noMatch') : t('projects.none') }}
        </p>
      </ListboxRoot>
      <template v-if="isAdmin">
        <div class="-mx-2 my-2 border-t border-hairline" />
        <RouterLink
          :to="{ name: 'settings-projects' }"
          class="flex h-11 items-center gap-3 rounded-lg px-3 text-base text-muted hover:bg-fill hover:text-primary"
          @click="open = false"
        >
          <Icon name="lucide:settings" />
          {{ t('picker.manage') }}
        </RouterLink>
      </template>
    </PopoverContent>
  </Popover>
</template>
