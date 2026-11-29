<script setup lang="ts">
import { useMutation, useQueryClient } from '@tanstack/vue-query'

import { identity } from '@/api/identity'
import Notice from '@/components/app/Notice.vue'
import PageHeader from '@/components/app/PageHeader.vue'
import SubNav from '@/components/app/SubNav.vue'
import Icon from '@/components/Icon.vue'
import { Panel } from '@/components/ui/panel'
import { segmentedItem, segmentedTrack } from '@/components/ui/segmented'
import { accents, themes, useAppearance } from '@/composables/useAppearance'
import { sessionKey } from '@/composables/useSession'
import type { AccountUpdate, Me } from '@/generated'
import { describeError } from '@/lib/errors'
import { accountPages } from '@/lib/navigation'
import { useI18n } from '@/plugins/i18n'

const { t } = useI18n()
const queryClient = useQueryClient()
const { theme, accent, setTheme, setAccent } = useAppearance()

/** Applies at once, then saves to the account so every browser it signs in to looks the same. */
const save = useMutation({
  mutationFn: (change: AccountUpdate) => identity.updateAccount(change),
  onSuccess: (account) => queryClient.setQueryData<Me | null>(sessionKey, (me) => (me ? { ...me, user: account } : me)),
})

const themeIcons = { system: 'lucide:monitor', dark: 'lucide:moon', light: 'lucide:sun' } as const
</script>

<template>
  <div>
    <SubNav
      label="nav.account"
      :pages="accountPages"
    />
    <PageHeader
      class="mt-8"
      :title="t('appearance.title')"
      :lead="t('appearance.saved')"
    />
    <Notice
      v-if="save.error.value"
      class="mt-8"
      :message="describeError(save.error.value)"
    />

    <div class="mt-10 grid gap-8 lg:grid-cols-2">
      <Panel :title="t('appearance.theme')">
        <div
          role="radiogroup"
          :aria-label="t('appearance.theme')"
          :class="segmentedTrack"
        >
          <button
            v-for="option in themes"
            :key="option"
            type="button"
            role="radio"
            :aria-checked="theme === option"
            :class="segmentedItem({ size: 'md' })"
            @click="(setTheme(option), save.mutate({ theme: option }))"
          >
            <Icon :name="themeIcons[option]" />
            {{ t(`appearance.themes.${option}`) }}
          </button>
        </div>
      </Panel>

      <Panel :title="t('appearance.accent')">
        <div
          role="radiogroup"
          :aria-label="t('appearance.accent')"
          class="flex flex-wrap gap-3"
        >
          <button
            v-for="option in accents"
            :key="option"
            type="button"
            role="radio"
            :aria-checked="accent === option"
            class="flex h-control-lg min-w-40 cursor-pointer items-center gap-3 rounded-control bg-fill px-4 text-lg font-semibold transition-colors hover:bg-fill-strong aria-checked:ring-2 aria-checked:ring-ring motion-safe:duration-100"
            @click="(setAccent(option), save.mutate({ accent: option }))"
          >
            <span
              :data-accent="option"
              class="grid size-8 place-items-center rounded-full bg-accent text-accent-foreground"
            >
              <Icon
                v-if="accent === option"
                name="lucide:check"
                size="18"
              />
            </span>
            {{ t(`appearance.accents.${option}`) }}
          </button>
        </div>
      </Panel>
    </div>
  </div>
</template>
