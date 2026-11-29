<script setup lang="ts">
import CopyButton from '~/components/CopyButton.vue'
import LiveCheck from '~/components/domain/LiveCheck.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Sheet, SheetContent, SheetDescription, SheetTitle } from '~/components/ui/sheet'
import { instance } from '~/data/mock'
import ShellA from '~/pages/shell/A.vue'

type State = 'done' | 'waiting' | 'wrong' | 'later'

const items: { title: string; state: State; type?: string; name?: string; value?: string; note?: string }[] = [
  { title: 'Domain added', state: 'done', note: 'Redirects to https://schlafteq.com/de-de' },
  { title: 'A record', state: 'done', type: 'A', name: '@', value: instance.ipv4 },
  { title: 'AAAA record', state: 'waiting', type: 'AAAA', name: '@', value: instance.ipv6, note: 'Not found yet' },
  { title: 'www record', state: 'wrong', type: 'CNAME', name: 'www', value: instance.host, note: 'Points to schlafteq-de.myshopify.com' },
  { title: 'Certificate', state: 'later', note: "Requested from Let's Encrypt once A and www point here" },
]
</script>

<template>
  <ShellA />
  <Sheet :open="true">
    <SheetContent
      @open-auto-focus.prevent
      side="right"
      class="flex w-full flex-col gap-0 p-0 sm:max-w-[500px]"
    >
      <div class="border-b border-hairline px-6 pt-6 pb-5 select-none">
        <SheetTitle class="text-xl leading-7 text-primary">schlafteq.de</SheetTitle>
        <SheetDescription class="mt-1 text-sm text-muted">Pending DNS · 2 of 5 done</SheetDescription>
      </div>
      <ol class="flex min-h-0 flex-1 flex-col overflow-y-auto px-6 py-5">
        <li
          v-for="(item, i) in items"
          :key="item.title"
          class="relative flex gap-4 pb-6 last:pb-0"
        >
          <span
            v-if="i < items.length - 1"
            aria-hidden="true"
            class="absolute top-7 bottom-1 left-[11px] w-px"
            :class="item.state === 'done' ? 'bg-border-strong' : 'bg-hairline'"
          />
          <span
            class="relative grid size-6 shrink-0 place-items-center rounded-full"
            :class="{
              'bg-fill-strong text-status-up': item.state === 'done',
              'bg-fill-strong': item.state === 'waiting',
              'bg-destructive/12 text-destructive': item.state === 'wrong',
              'border border-dashed border-border-strong': item.state === 'later',
            }"
          >
            <Icon
              v-if="item.state === 'done'"
              name="lucide:check"
              size="14"
            />
            <Icon
              v-else-if="item.state === 'wrong'"
              name="lucide:x"
              size="14"
            />
            <template v-else-if="item.state === 'waiting'">
              <span class="absolute size-3 rounded-full bg-accent-text/35 motion-safe:animate-ping" />
              <span class="size-2 rounded-full bg-accent-text" />
            </template>
          </span>
          <div class="min-w-0 flex-1 pt-0.5">
            <p
              class="text-sm font-medium select-none"
              :class="item.state === 'later' ? 'text-muted' : 'text-primary'"
            >
              {{ item.title }}
            </p>
            <p
              v-if="item.note"
              class="text-sm select-none"
              :class="item.state === 'wrong' ? 'text-destructive' : 'text-muted'"
            >
              {{ item.note }}
            </p>
            <div
              v-if="item.value && item.state !== 'done'"
              class="mt-2.5 grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-4 gap-y-1 rounded-control bg-fill py-2 pr-1.5 pl-3.5 text-sm"
            >
              <span class="text-muted select-none">Type</span>
              <span class="font-medium text-primary">{{ item.type }}</span>
              <span class="text-muted select-none">Name</span>
              <span class="flex items-center justify-between gap-1">
                <span class="font-mono text-primary">{{ item.name }}</span>
                <CopyButton :value="item.name ?? ''" />
              </span>
              <span class="text-muted select-none">Value</span>
              <span class="flex min-w-0 items-center justify-between gap-1">
                <span class="truncate font-mono text-primary">{{ item.value }}</span>
                <CopyButton :value="item.value" />
              </span>
            </div>
            <p
              v-else-if="item.value"
              class="font-mono text-sm text-muted"
            >
              {{ item.name }} → {{ item.value }}
            </p>
          </div>
        </li>
      </ol>
      <div class="flex flex-col gap-3 border-t border-hairline px-6 py-4">
        <LiveCheck />
        <div class="flex justify-end gap-2 select-none">
          <Button variant="ghost">Remove domain</Button>
          <Button variant="fill">Close</Button>
        </div>
      </div>
    </SheetContent>
  </Sheet>
</template>
