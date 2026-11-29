<script setup lang="ts">
import Icon from '@/components/Icon.vue'
import ListCard from '@/components/app/ListCard.vue'
import { Avatar } from '@/components/ui/avatar'
import { Skeleton } from '@/components/ui/skeleton'
import { byDay, useAuditText } from '@/composables/useAuditText'
import type { AuditEntry } from '@/generated'
import { formatDateTime, formatTime } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

/** The instance log, variant B: a feed of sentences under day headings, each led by who did it. */
const props = defineProps<{ entries: AuditEntry[] | undefined }>()
const { t } = useI18n()
const { actor, what, changes } = useAuditText()
const days = computed(() => byDay(props.entries ?? []))
const icons = { cli: 'lucide:terminal', system: 'lucide:bot' } as const
</script>

<template>
  <div>
    <ListCard
      v-if="!entries"
      aria-hidden="true"
    >
      <li
        v-for="i in 5"
        :key="i"
        class="px-5 py-5 sm:px-7"
      >
        <Skeleton class="h-10 w-full" />
      </li>
    </ListCard>
    <section
      v-for="group in days"
      :key="group.day"
      class="not-first:mt-10"
    >
      <h2 class="text-title">{{ group.label }}</h2>
      <ListCard
        class="mt-4"
        :label="group.label"
      >
        <li
          v-for="entry in group.entries"
          :key="entry.id"
          class="flex items-start gap-4 px-5 py-4 sm:px-7"
          data-testid="audit-row"
        >
          <Avatar
            v-if="entry.actor.kind === 'user' || entry.actor.kind === 'token'"
            :name="entry.actor.name"
            class="shrink-0"
          />
          <span
            v-else
            class="grid size-10 shrink-0 place-items-center rounded-full bg-fill-strong"
          >
            <Icon
              :name="icons[entry.actor.kind]"
              size="20"
            />
          </span>
          <div class="min-w-0 flex-1 pt-2">
            <p class="break-words">
              <span class="font-semibold">{{ actor(entry) }}</span>
              {{ what(entry) }}
            </p>
            <ul
              v-if="changes(entry).length > 0"
              class="mt-2 flex flex-wrap gap-2"
            >
              <li
                v-for="change in changes(entry)"
                :key="change.field"
                class="max-w-full rounded-md bg-fill px-2.5 py-1 break-words text-muted"
              >
                {{ change.field }}: {{ change.before }} → <span class="text-primary">{{ change.after }}</span>
              </li>
            </ul>
          </div>
          <span
            class="shrink-0 pt-2 text-muted tabular-nums select-none"
            :title="formatDateTime(entry.at)"
          >
            {{ formatTime(entry.at) }}
          </span>
        </li>
      </ListCard>
    </section>
  </div>
</template>
