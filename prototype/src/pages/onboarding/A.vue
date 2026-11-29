<script setup lang="ts">
import RecordsTable from '~/components/domain/RecordsTable.vue'
import LiveCheck from '~/components/domain/LiveCheck.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '~/components/ui/dialog'
import { onboardingRecords } from '~/data/mock'
import ShellA from '~/pages/shell/A.vue'

const steps = [
  { label: 'Domain', state: 'done' },
  { label: 'DNS records', state: 'current' },
  { label: 'Certificate', state: 'next' },
] as const
</script>

<template>
  <ShellA />
  <Dialog :open="true">
    <DialogContent
      @open-auto-focus.prevent
      class="max-w-[720px] gap-0 rounded-panel border border-hairline p-0 max-sm:px-0"
      body-class="mx-0 gap-0 px-0"
    >
      <div class="flex flex-col gap-5 px-6 pt-6 pb-5 select-none max-sm:px-4">
        <div>
          <DialogTitle class="text-xl leading-7">Add a domain</DialogTitle>
          <DialogDescription class="mt-1 text-sm text-muted">schlafteq.de in Gesundheitshaus, redirects to https://schlafteq.com/de-de</DialogDescription>
        </div>
        <ol class="flex items-center gap-2 text-sm">
          <template
            v-for="(step, i) in steps"
            :key="step.label"
          >
            <li
              v-if="i > 0"
              aria-hidden="true"
              class="h-px flex-1"
              :class="step.state === 'next' ? 'bg-hairline' : 'bg-border-strong'"
            />
            <li
              class="flex items-center gap-2"
              :aria-current="step.state === 'current' ? 'step' : undefined"
            >
              <span
                class="grid size-6 place-items-center rounded-full"
                :class="{
                  'bg-fill-strong text-status-up': step.state === 'done',
                  'bg-accent text-accent-foreground': step.state === 'current',
                  'border border-border-strong': step.state === 'next',
                }"
              >
                <Icon
                  v-if="step.state === 'done'"
                  name="lucide:check"
                  size="14"
                />
                <span
                  v-else-if="step.state === 'current'"
                  class="size-2 rounded-full bg-accent-foreground"
                />
              </span>
              <span
                :class="[step.state === 'current' ? 'font-semibold text-primary' : step.state === 'done' ? 'text-foreground' : 'text-muted', step.state !== 'current' && 'max-sm:sr-only']"
                >{{ step.label }}</span
              >
            </li>
          </template>
        </ol>
      </div>
      <div class="flex min-w-0 flex-col gap-4 border-t border-hairline px-6 pt-5 pb-6 max-sm:px-4">
        <p class="text-sm text-foreground select-none">Set these records at the DNS provider of <span class="font-medium text-primary">schlafteq.de</span>. ApexSSL checks them on its own and requests the certificate once A and www point here.</p>
        <div class="scroll-fade-x overflow-x-auto rounded-panel border border-hairline bg-card">
          <RecordsTable
            class="min-w-[560px]" :records="onboardingRecords" />
        </div>
        <p class="text-sm text-muted select-none">Remove any other A or AAAA records on @, or some visitors still reach the old host.</p>
        <LiveCheck />
      </div>
      <div class="flex flex-wrap items-center gap-2 border-t border-hairline bg-surface px-6 py-4 select-none max-sm:px-4">
        <Button variant="ghost">
          <Icon name="lucide:arrow-left" />
          Back
        </Button>
        <span class="ml-auto text-sm text-muted max-sm:hidden">Waiting for 2 records</span>
        <Button variant="fill">Finish later</Button>
        <Button
          variant="accent"
          disabled
          >Continue</Button
        >
      </div>
    </DialogContent>
  </Dialog>
</template>
