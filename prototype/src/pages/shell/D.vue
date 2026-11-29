<script setup lang="ts">
import AttentionFilter from '~/components/frame/AttentionFilter.vue'
import DomainsTable from '~/components/frame/DomainsTable.vue'
import FilterField from '~/components/frame/FilterField.vue'
import ScopeShell from '~/components/frame/ScopeShell.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { domains } from '~/data/mock'

const attention = domains.filter((d) => d.status !== 'active').length
</script>

<template>
  <ScopeShell tab="Overview">
    <main class="min-h-0 flex-1 overflow-y-auto">
      <div class="mx-auto flex max-w-[1400px] flex-col gap-4 px-shell-page-x py-6">
        <h1 class="sr-only">Overview</h1>
        <div class="flex flex-wrap items-center gap-3 select-none">
          <FilterField placeholder="Filter domains" />
          <AttentionFilter
            :total="domains.length"
            :attention="attention"
          />
          <Button
            variant="accent"
            class="ml-auto h-9 px-3.5 shadow-none"
          >
            <Icon name="lucide:plus" />
            Add domain
          </Button>
        </div>
        <DomainsTable
          :domains="domains"
          grouped
        />
      </div>
    </main>
  </ScopeShell>
</template>
