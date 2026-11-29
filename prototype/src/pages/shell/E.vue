<script setup lang="ts">
import AttentionFilter from '~/components/frame/AttentionFilter.vue'
import DomainsTable from '~/components/frame/DomainsTable.vue'
import FilterField from '~/components/frame/FilterField.vue'
import ProjectCard from '~/components/frame/ProjectCard.vue'
import ScopeShell from '~/components/frame/ScopeShell.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { domains, projects } from '~/data/mock'

const attention = domains.filter((d) => d.status !== 'active').length
</script>

<template>
  <ScopeShell tab="Overview">
    <main class="min-h-0 flex-1 overflow-y-auto">
      <div class="mx-auto flex max-w-[1400px] flex-col gap-4 px-shell-page-x py-6">
        <h1 class="sr-only">Overview</h1>
        <div class="flex flex-wrap items-center gap-3 select-none">
          <FilterField placeholder="Filter projects and domains" />
          <AttentionFilter
            :total="domains.length"
            :attention="attention"
          />
          <Button
            variant="fill"
            class="ml-auto h-9 px-3.5 max-sm:hidden"
          >
            New project
          </Button>
          <Button
            variant="accent"
            class="h-9 px-3.5 shadow-none max-sm:ml-auto"
          >
            <Icon name="lucide:plus" />
            Add domain
          </Button>
        </div>
        <section
          aria-label="Projects"
          class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-5"
        >
          <ProjectCard
            v-for="p in projects"
            :key="p.id"
            :project="p"
          />
        </section>
        <h2 class="sr-only">Domains</h2>
        <DomainsTable
          :domains="domains"
          show-project
        />
      </div>
    </main>
  </ScopeShell>
</template>
