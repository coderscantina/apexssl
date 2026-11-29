<script setup lang="ts">
import Notice from '@/components/app/Notice.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Sheet, SheetContent, SheetDescription, SheetTitle } from '@/components/ui/sheet'
import { useMoveDomain } from '@/composables/useMoveDomain'
import type { Domain, Member } from '@/generated'
import { describeError } from '@/lib/errors'
import { useI18n } from '@/plugins/i18n'

/**
 * Moving a domain, variant B: from one project to another, then who loses and who gets access
 * by name, and what goes along.
 */
const props = defineProps<{ domain: Domain }>()
const open = defineModel<boolean>('open', { required: true })
const { t, tc } = useI18n()
const { target, others, chosen, fromMembers, toMembers, lose, gain, move, submit } = useMoveDomain(
  toRef(props, 'domain'),
  open
)
const names = (members: Member[] | undefined) => (members?.length ? members.map(({ name }) => name).join(', ') : t('move.nobody'))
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
      <SheetDescription class="sr-only">{{ t('move.which') }}</SheetDescription>

      <form
        class="mt-7"
        @submit.prevent="submit"
      >
        <div class="rounded-panel bg-fill px-5 py-4">
          <p class="text-sm font-semibold text-muted select-none">{{ t('move.from') }}</p>
          <p class="mt-1 text-title font-bold break-words">{{ domain.project_name }}</p>
          <p class="mt-1 text-muted">{{ names(fromMembers) }}</p>
        </div>
        <div
          class="grid h-10 place-items-center text-muted"
          aria-hidden="true"
        >
          <Icon
            name="lucide:arrow-down"
            size="22"
          />
        </div>
        <div class="rounded-panel border border-hairline px-5 py-4">
          <label
            for="move-to"
            class="block text-sm font-semibold text-muted"
          >
            {{ t('move.to') }}
          </label>
          <Select v-model="target">
            <SelectTrigger
              id="move-to"
              class="mt-2 h-14 w-full bg-surface text-lg font-semibold"
            >
              <SelectValue :placeholder="t('move.pick')" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="project in others"
                :key="project.id"
                :value="project.id"
                class="text-base"
              >
                {{ project.name }}
              </SelectItem>
            </SelectContent>
          </Select>
          <p
            v-if="chosen"
            class="mt-2 text-muted"
          >
            {{ names(toMembers) }}
          </p>
        </div>

        <dl
          v-if="chosen"
          class="mt-6 grid gap-3 sm:grid-cols-2"
        >
          <div class="rounded-panel bg-card px-5 py-4 ring-1 ring-hairline ring-inset">
            <dt class="flex items-center gap-2 font-semibold select-none">
              <Icon name="lucide:user-minus" />
              {{ t('move.lose') }}
            </dt>
            <dd class="mt-1 text-muted">{{ names(lose) }}</dd>
          </div>
          <div class="rounded-panel bg-card px-5 py-4 ring-1 ring-hairline ring-inset">
            <dt class="flex items-center gap-2 font-semibold select-none">
              <Icon name="lucide:user-plus" />
              {{ t('move.gain') }}
            </dt>
            <dd class="mt-1 text-muted">{{ names(gain) }}</dd>
          </div>
          <div class="rounded-panel bg-card px-5 py-4 ring-1 ring-hairline ring-inset sm:col-span-2">
            <dt class="flex items-center gap-2 font-semibold select-none">
              <Icon name="lucide:package" />
              {{ t('move.keeps') }}
            </dt>
            <dd class="mt-1 text-muted">
              {{
                domain.rule_count > 0
                  ? t('move.keepsList', { rules: tc('rules.count', domain.rule_count, { count: domain.rule_count.toLocaleString('en') }) })
                  : t('move.keepsNoRules')
              }}
            </dd>
          </div>
        </dl>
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
