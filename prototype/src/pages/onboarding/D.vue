<script setup lang="ts">
import DnsSetup from '~/components/domain/DnsSetup.vue'
import AttentionFilter from '~/components/frame/AttentionFilter.vue'
import DomainsTable from '~/components/frame/DomainsTable.vue'
import ScopeShell from '~/components/frame/ScopeShell.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Input } from '~/components/ui/input'
import { projectDomains } from '~/data/mock'

const list = projectDomains('gesundheitshaus')
const attention = list.filter((d) => d.status !== 'active').length
</script>

<template>
  <ScopeShell
    tab="Domains"
    project="gesundheitshaus"
  >
    <main class="min-h-0 flex-1 overflow-y-auto">
      <div class="mx-auto flex max-w-[1400px] flex-col gap-4 px-shell-page-x py-6">
        <h1 class="sr-only">Domains</h1>
        <div class="flex flex-wrap items-center gap-3">
          <form
            class="flex w-full max-w-md min-w-0 flex-1 basis-72 items-center gap-2"
            @submit.prevent
          >
            <div class="relative min-w-0 flex-1">
              <Icon
                name="lucide:globe"
                size="15"
                class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-muted"
              />
              <Input
                placeholder="Add a domain, like example.com"
                aria-label="Domain to add"
                class="h-9 pl-9 text-sm shadow-none"
              />
            </div>
            <Button
              variant="accent"
              class="h-9 px-3.5 shadow-none"
              >Add</Button
            >
          </form>
          <AttentionFilter
            :total="list.length"
            :attention="attention"
            class="ml-auto select-none"
          />
        </div>
        <DomainsTable
          :domains="list"
          expanded="schlafteq.de"
        >
          <template #expand>
            <DnsSetup />
          </template>
        </DomainsTable>
      </div>
    </main>
  </ScopeShell>
</template>
