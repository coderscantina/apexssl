<script setup lang="ts">
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { useScope } from '@/composables/useScope'
import { useSession } from '@/composables/useSession'
import { useI18n } from '@/plugins/i18n'

/** Which project the screens show. Admins also get "All projects". */
const { t } = useI18n()
const { isAdmin } = useSession()
const { projects, project, choose } = useScope()

const ALL = 'all'
const picked = computed({
  get: () => project.value?.id ?? ALL,
  set: (id: string) => choose(id === ALL ? null : id),
})
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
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
    </DropdownMenuTrigger>
    <DropdownMenuContent
      align="end"
      class="max-h-[min(32rem,var(--reka-dropdown-menu-content-available-height))] w-72 overflow-y-auto"
    >
      <DropdownMenuLabel>{{ t('projects.label') }}</DropdownMenuLabel>
      <DropdownMenuRadioGroup v-model="picked">
        <DropdownMenuRadioItem
          v-if="isAdmin"
          :value="ALL"
          class="py-2.5 text-base"
        >
          {{ t('projects.all') }}
        </DropdownMenuRadioItem>
        <DropdownMenuRadioItem
          v-for="item in projects"
          :key="item.id"
          :value="item.id"
          class="gap-3 py-2.5 text-base"
        >
          <span class="min-w-0 flex-1 truncate">{{ item.name }}</span>
          <span class="text-xs text-muted">{{ t(`roles.${item.role}`) }}</span>
        </DropdownMenuRadioItem>
      </DropdownMenuRadioGroup>
      <p
        v-if="projects.length === 0 && !isAdmin"
        class="px-2 py-2 text-sm text-muted"
      >
        {{ t('projects.none') }}
      </p>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
