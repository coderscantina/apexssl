<script setup lang="ts">
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'

import { instance } from '@/api/redirects'
import Notice from '@/components/app/Notice.vue'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { domainsKey } from '@/composables/useDomains'
import { useSession } from '@/composables/useSession'
import { describeError } from '@/lib/errors'
import { useI18n } from '@/plugins/i18n'

/**
 * Shown while the instance has no public IPv4: no A record can be named until an admin confirms
 * the address. Admins confirm it here, everyone else is told to ask.
 */
const { t } = useI18n()
const { isAdmin } = useSession()
const queryClient = useQueryClient()

const settings = useQuery({ queryKey: ['admin', 'settings'], queryFn: instance.settings, enabled: isAdmin })
const typed = ref('')
const save = useMutation({
  mutationFn: (ip: string) => instance.update({ public_ipv4: ip }),
  onSuccess: (answer) => {
    queryClient.setQueryData(['admin', 'settings'], answer)
    void queryClient.invalidateQueries({ queryKey: domainsKey })
  },
})
</script>

<template>
  <section
    class="rounded-panel border border-problem-text/30 bg-problem-tint p-5 sm:p-7"
    data-testid="server-address"
  >
    <h2 class="text-title">{{ t('domain.addressTitle') }}</h2>
    <template v-if="isAdmin">
      <p class="mt-2">
        {{
          settings.data.value?.detected_ipv4
            ? t('domain.addressDetected', { ip: settings.data.value.detected_ipv4 })
            : t('domain.addressUnknown')
        }}
      </p>
      <Button
        v-if="settings.data.value?.detected_ipv4"
        variant="accent"
        class="mt-5"
        :loading="save.isPending.value"
        @click="save.mutate(settings.data.value.detected_ipv4)"
      >
        {{ t('domain.addressUse', { ip: settings.data.value.detected_ipv4 }) }}
      </Button>
      <form
        v-else
        class="mt-5 flex flex-wrap gap-2"
        @submit.prevent="save.mutate(typed.trim())"
      >
        <Input
          v-model="typed"
          required
          :aria-label="t('domain.addressField')"
          placeholder="203.0.113.10"
          class="max-w-xs font-mono text-base"
        />
        <Button
          type="submit"
          variant="accent"
          :loading="save.isPending.value"
        >
          {{ t('domain.addressSave') }}
        </Button>
      </form>
      <Notice
        v-if="save.error.value"
        class="mt-4"
        :message="describeError(save.error.value)"
      />
    </template>
    <p
      v-else
      class="mt-2"
    >
      {{ t('domain.addressAsk') }}
    </p>
  </section>
</template>
