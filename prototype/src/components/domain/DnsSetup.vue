<script setup lang="ts">
import CopyButton from '~/components/CopyButton.vue'
import Icon from '~/components/Icon.vue'
import RecordCheck from '~/components/RecordCheck.vue'
import { Button } from '~/components/ui/button'
import { onboardingRecords } from '~/data/mock'

/** The records a domain still needs, each with a copy button, what was found and its check. */
</script>

<template>
  <div>
    <div class="flex flex-wrap items-start gap-x-6 gap-y-3">
      <div class="min-w-0 flex-1 select-none">
        <p class="text-sm font-medium text-primary">Set these records at your DNS provider</p>
        <p class="text-sm text-muted">The certificate is requested once A and www point here. Remove other A and AAAA records on @.</p>
      </div>
      <div class="flex items-center gap-3 text-sm text-muted select-none">
        <span class="relative grid size-3 place-items-center">
          <span class="absolute size-3 rounded-full bg-accent-text/35 motion-safe:animate-ping" />
          <span class="size-2 rounded-full bg-accent-text" />
        </span>
        <span>Checked 14:02:31</span>
        <Button
          variant="fill"
          size="sm"
        >
          <Icon name="lucide:refresh-cw" />
          Check now
        </Button>
      </div>
    </div>
    <div class="mt-4 grid gap-2">
      <div
        v-for="r in onboardingRecords"
        :key="r.type + r.name"
        class="grid grid-cols-[64px_64px_minmax(0,1fr)_200px] items-center gap-4 rounded-control border border-hairline bg-card px-4 py-2.5 max-md:grid-cols-[48px_48px_minmax(0,1fr)]"
        :class="r.state === 'wrong' && 'border-destructive/30 bg-destructive/[0.06]'"
      >
        <span class="text-sm font-semibold text-primary select-none">{{ r.type }}</span>
        <span class="font-mono text-primary">{{ r.name }}</span>
        <div class="min-w-0">
          <div class="flex min-w-0 items-center gap-1">
            <span class="truncate font-mono text-primary">{{ r.value }}</span>
            <CopyButton :value="r.value" />
          </div>
          <p
            v-if="r.seen"
            class="truncate text-xs text-primary/72"
          >
            Now points to <span class="font-mono">{{ r.seen }}</span>
          </p>
        </div>
        <RecordCheck
          :record="r"
          class="max-md:col-span-3"
        />
      </div>
    </div>
  </div>
</template>
