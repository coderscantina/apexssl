<script setup lang="ts">
import { ListboxContent, ListboxFilter, ListboxItem, ListboxRoot } from 'reka-ui'

import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { ALL_PROJECTS, useProjectPicker } from '@/composables/useProjectPicker'
import type { DomainSummary } from '@/generated'
import { needsYou } from '@/lib/domains'
import { useI18n } from '@/plugins/i18n'

/**
 * Which project the screens show, variant B: each project with its domains named, so it is
 * recognised by what it holds, and how many of them need the user.
 */
const { t, tc } = useI18n()
const { open, query, isAdmin, project, picked, searchable, showAll, shown, pick, domainTotal, domainsOf } =
  useProjectPicker()
const SHOWN = 3
const names = (list: DomainSummary[]) => list.slice(0, SHOWN).map(({ name }) => name).join(', ')
const problems = (list: DomainSummary[]) => list.filter(needsYou).length
const row =
  'flex cursor-pointer items-start gap-3 rounded-lg px-3 py-3 outline-none select-none data-[highlighted]:bg-fill'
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
      class="max-h-none w-[26rem] p-2 max-sm:w-[calc(100vw-2rem)]"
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
        <ListboxContent class="max-h-[min(36rem,calc(100dvh-14rem))] overflow-y-auto">
          <ListboxItem
            v-if="showAll"
            :value="ALL_PROJECTS"
            :class="row"
          >
            <Icon
              name="lucide:check"
              class="mt-0.5 shrink-0"
              :class="picked === ALL_PROJECTS ? 'text-primary' : 'invisible'"
            />
            <span class="min-w-0 flex-1">
              <span class="block text-lg leading-snug font-semibold">{{ t('projects.all') }}</span>
              <span class="block text-sm text-muted tabular-nums">{{ tc('projects.domains', domainTotal) }}</span>
            </span>
          </ListboxItem>
          <ListboxItem
            v-for="item in shown"
            :key="item.id"
            :value="item.id"
            :class="row"
          >
            <Icon
              name="lucide:check"
              class="mt-0.5 shrink-0"
              :class="picked === item.id ? 'text-primary' : 'invisible'"
            />
            <span class="min-w-0 flex-1">
              <span class="flex items-baseline gap-3">
                <span class="min-w-0 flex-1 truncate text-lg leading-snug font-semibold">{{ item.name }}</span>
                <span
                  v-if="!isAdmin"
                  class="shrink-0 text-sm text-muted"
                >
                  {{ t(`roles.${item.role}`) }}
                </span>
              </span>
              <span class="block truncate text-sm text-muted">
                <template v-if="domainsOf(item.id).length > 0">
                  {{ names(domainsOf(item.id)) }}
                  <template v-if="domainsOf(item.id).length > SHOWN">
                    {{ t('picker.more', { count: domainsOf(item.id).length - SHOWN }) }}
                  </template>
                </template>
                <template v-else>{{ t('picker.noDomains') }}</template>
              </span>
              <span
                v-if="problems(domainsOf(item.id)) > 0"
                class="mt-1 flex items-center gap-1.5 text-sm font-semibold text-problem-text"
              >
                <Icon
                  name="lucide:triangle-alert"
                  size="15"
                />
                {{ tc('picker.needsYou', problems(domainsOf(item.id))) }}
              </span>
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
