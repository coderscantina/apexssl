<script setup lang="ts">
import CopyButton from '~/components/CopyButton.vue'
import RecordCheck from '~/components/RecordCheck.vue'
import type { DnsRecord } from '~/data/mock'

/** The records a domain needs, each with copy buttons and its live check. */
defineProps<{ records: DnsRecord[] }>()
</script>

<template>
  <table class="w-full text-sm">
    <thead class="select-none">
      <tr class="border-b border-divider bg-fill text-left text-muted">
        <th class="h-10 w-20 pl-4 font-medium">Type</th>
        <th class="h-10 w-20 font-medium">Name</th>
        <th class="h-10 font-medium">Value</th>
        <th class="h-10 w-44 pr-4 font-medium">Check</th>
      </tr>
    </thead>
    <tbody>
      <tr
        v-for="r in records"
        :key="r.type + r.name"
        class="border-b border-divider last:border-0"
      >
        <td class="h-14 pl-4 font-medium text-primary">{{ r.type }}</td>
        <td>
          <span class="font-mono text-primary">{{ r.name }}</span>
        </td>
        <td class="max-w-0 py-2">
          <div class="flex min-w-0 items-center gap-1">
            <span class="truncate font-mono text-primary">{{ r.value }}</span>
            <CopyButton :value="r.value" />
          </div>
          <p
            v-if="r.seen"
            class="truncate text-xs text-muted"
          >
            Now <span class="font-mono">{{ r.seen }}</span>
          </p>
        </td>
        <td class="pr-4">
          <RecordCheck :record="r" />
        </td>
      </tr>
    </tbody>
  </table>
</template>
