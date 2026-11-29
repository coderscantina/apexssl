<script setup lang="ts">
import ListCard from '@/components/app/ListCard.vue'
import Icon from '@/components/Icon.vue'
import { EmptyState } from '@/components/ui/empty-state'
import { useScope } from '@/composables/useScope'
import { useI18n } from '@/plugins/i18n'

/** For a page about one project while the picker says "All projects": choose one here. */
const { t, tc } = useI18n()
const { projects, choose } = useScope()
</script>

<template>
  <section class="mt-10">
    <h2 class="text-title">{{ t('projects.pickTitle') }}</h2>
    <p class="mt-1 text-muted">{{ t('projects.pickBody') }}</p>
    <ListCard
      v-if="projects.length > 0"
      class="mt-5"
    >
      <li
        v-for="project in projects"
        :key="project.id"
      >
        <button
          type="button"
          class="flex w-full cursor-pointer items-center gap-4 px-5 py-5 text-left transition-colors hover:bg-fill sm:px-7"
          @click="choose(project.id)"
        >
          <span class="min-w-0 flex-1 truncate text-xl font-semibold">{{ project.name }}</span>
          <span class="text-muted tabular-nums">{{ tc('projects.domains', project.domain_count) }}</span>
          <Icon
            name="lucide:chevron-right"
            size="20"
            class="text-muted"
          />
        </button>
      </li>
    </ListCard>
    <EmptyState
      v-else
      class="mt-5"
      icon="lucide:folder"
      :title="t('projects.none')"
    />
  </section>
</template>
