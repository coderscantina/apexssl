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
import { useI18n } from '@/plugins/i18n'

/** Placeholder until projects load from the API: "All projects" is the only choice. */
const { t } = useI18n()
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
      <Button
        variant="ghost"
        class="min-w-0 shrink px-3"
      >
        <span class="truncate">{{ t('projects.all') }}</span>
        <Icon
          name="lucide:chevron-down"
          class="text-muted"
        />
      </Button>
    </DropdownMenuTrigger>
    <DropdownMenuContent
      align="end"
      class="min-w-56"
    >
      <DropdownMenuLabel>{{ t('projects.label') }}</DropdownMenuLabel>
      <DropdownMenuRadioGroup model-value="all">
        <DropdownMenuRadioItem value="all">{{ t('projects.all') }}</DropdownMenuRadioItem>
      </DropdownMenuRadioGroup>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
