<script setup lang="ts">
import { RadioGroupItem, RadioGroupRoot } from 'reka-ui'

import Notice from '@/components/app/Notice.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Sheet, SheetContent, SheetDescription, SheetTitle } from '@/components/ui/sheet'
import { useMoveDomain } from '@/composables/useMoveDomain'
import type { Domain } from '@/generated'
import { describeError } from '@/lib/errors'
import { useI18n } from '@/plugins/i18n'

/** Moving a domain, variant A: the projects it can go to as large choices, then one sentence on what follows. */
const props = defineProps<{ domain: Domain }>()
const open = defineModel<boolean>('open', { required: true })
const { t } = useI18n()
const { target, others, chosen, move, submit } = useMoveDomain(toRef(props, 'domain'), open)
const model = computed({
  get: () => target.value ?? undefined,
  set: (id: string | undefined) => (target.value = id ?? null),
})
</script>

<template>
  <Sheet v-model:open="open">
    <SheetContent
      class="flex flex-col gap-0 overflow-y-auto px-6 pt-7 pb-8 sm:px-8"
      data-testid="move-sheet"
    >
      <SheetTitle class="pr-10 font-heading text-[2rem] leading-[1.1] font-extrabold break-words">
        {{ t('move.title', { domain: domain.name }) }}
      </SheetTitle>
      <SheetDescription class="mt-2 text-base text-muted">
        {{ t('move.lead', { project: domain.project_name }) }}
      </SheetDescription>

      <form
        class="mt-7"
        @submit.prevent="submit"
      >
        <p class="mb-3 font-semibold select-none">{{ t('move.which') }}</p>
        <RadioGroupRoot
          v-model="model"
          :aria-label="t('move.which')"
          class="flex flex-col gap-2.5"
        >
          <RadioGroupItem
            v-for="project in others"
            :key="project.id"
            :value="project.id"
            class="flex cursor-pointer items-start gap-4 rounded-panel px-5 py-4 text-left transition-colors select-none data-[state=checked]:bg-accent data-[state=checked]:text-accent-foreground data-[state=unchecked]:bg-fill data-[state=unchecked]:hover:bg-fill-strong motion-safe:duration-100"
          >
            <span
              class="mt-0.5 grid size-7 shrink-0 place-items-center rounded-full border-2"
              :class="target === project.id ? 'border-accent-foreground bg-accent-foreground text-accent' : 'border-muted'"
            >
              <Icon
                v-if="target === project.id"
                name="lucide:check"
                size="16"
              />
            </span>
            <span class="min-w-0">
              <span class="block text-title font-bold break-words">{{ project.name }}</span>
              <span class="mt-1 block text-base">
                {{ project.owners.length ? t('move.ownedBy', { names: project.owners.join(', ') }) : t('move.noOwner') }}
              </span>
            </span>
          </RadioGroupItem>
        </RadioGroupRoot>

        <p
          v-if="chosen"
          class="mt-6 text-lg"
        >
          {{ t('move.carries') }}
          {{ t('move.access', { from: domain.project_name, to: chosen.name }) }}
        </p>
        <p
          v-if="domain.transfer_pending"
          class="mt-3 text-muted"
        >
          {{ t('move.transfer') }}
        </p>

        <Button
          type="submit"
          variant="accent"
          size="lg"
          class="mt-6 w-full"
          :disabled="!chosen"
          :loading="move.isPending.value"
        >
          <Icon name="lucide:arrow-right-left" />
          {{ chosen ? t('move.submit', { project: chosen.name }) : t('move.pick') }}
        </Button>
      </form>
      <Notice
        v-if="move.error.value"
        class="mt-4"
        :message="describeError(move.error.value)"
      />
    </SheetContent>
  </Sheet>
</template>
