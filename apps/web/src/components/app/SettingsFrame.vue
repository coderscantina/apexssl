<script setup lang="ts">
import PickProject from '@/components/app/PickProject.vue'
import SubNav from '@/components/app/SubNav.vue'
import { EmptyState } from '@/components/ui/empty-state'
import { useScope } from '@/composables/useScope'
import { settingsPages } from '@/lib/navigation'
import { useI18n } from '@/plugins/i18n'

/**
 * The settings sub-navigation over a page. `project` pages show only with one picked project
 * the caller owns: "All projects" asks for one, and other roles get a plain refusal.
 */
const props = defineProps<{ project?: boolean; fallbackTitle?: string }>()
const { t } = useI18n()
const scope = useScope()
const ready = computed(() => !props.project || (scope.project.value !== null && scope.canManage.value))
</script>

<template>
  <div>
    <SubNav
      label="settings.sections"
      :pages="settingsPages"
    />
    <div class="mt-8">
      <slot v-if="ready" />
      <template v-else-if="!scope.isLoading.value">
        <h1 class="page-title">{{ fallbackTitle }}</h1>
        <PickProject v-if="scope.project.value === null" />
        <EmptyState
          v-else
          class="mt-10"
          icon="lucide:lock"
          :title="t('settings.ownersOnlyTitle')"
          :description="t('settings.ownersOnlyBody', { project: scope.project.value.name })"
        />
      </template>
    </div>
  </div>
</template>
