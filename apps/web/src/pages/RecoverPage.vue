<script setup lang="ts">
import { useMutation, useQuery } from '@tanstack/vue-query'

import { identity } from '@/api/identity'
import LinkPage from '@/components/app/LinkPage.vue'
import Notice from '@/components/app/Notice.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { useLinkToken } from '@/composables/useLinkToken'
import { useSession } from '@/composables/useSession'
import { describeError } from '@/lib/errors'
import { fromNow } from '@/lib/time'
import { createPasskey, deviceName } from '@/lib/webauthn'
import { useI18n } from '@/plugins/i18n'

const { t } = useI18n()
const router = useRouter()
const token = useLinkToken()
const { signedIn } = useSession()

const lookup = useQuery({
  queryKey: ['recovery', token],
  queryFn: () => identity.recoveryLookup(token.value),
  enabled: computed(() => token.value !== ''),
  retry: false,
  staleTime: 0,
  gcTime: 0,
})
const linkProblem = computed(() =>
  token.value === ''
    ? t('errors.linkUnknown')
    : lookup.error.value && describeError(lookup.error.value, { not_found: 'errors.linkUnknown' })
)

const recover = useMutation({
  mutationFn: async () => {
    const { challenge_id, options } = await identity.recoveryStart(token.value)
    const credential = await createPasskey(options)
    return identity.recoveryFinish({ challenge_id, credential, passkey_name: deviceName() })
  },
  onSuccess: (me) => {
    signedIn(me)
    void router.replace({ name: 'account' })
  },
})
</script>

<template>
  <LinkPage>
    <template v-if="linkProblem">
      <h1 class="page-title mt-12">{{ t('recover.brokenTitle') }}</h1>
      <p class="mt-6 text-lg text-muted">{{ linkProblem }} {{ t('recover.brokenLead') }}</p>
      <Button
        as-child
        size="lg"
        class="mt-10"
      >
        <RouterLink :to="{ name: 'sign-in' }">{{ t('invite.toSignIn') }}</RouterLink>
      </Button>
    </template>

    <div
      v-else-if="!lookup.data.value"
      class="mt-12 grid gap-4"
      aria-busy="true"
    >
      <Skeleton class="h-16 w-full" />
      <Skeleton class="h-6 w-3/4" />
    </div>

    <template v-else>
      <h1 class="page-title mt-12">{{ t('recover.title') }}</h1>
      <p class="mt-6 text-lg text-muted">{{ t('recover.lead', { name: lookup.data.value.name }) }}</p>
      <p class="mt-2 text-lg font-semibold break-all">{{ lookup.data.value.email }}</p>
      <Button
        variant="accent"
        size="lg"
        class="mt-10 w-full"
        :loading="recover.isPending.value"
        @click="recover.mutate()"
      >
        <Icon name="lucide:fingerprint" />
        {{ t('recover.button') }}
      </Button>
      <Notice
        v-if="recover.error.value"
        class="mt-4"
        :message="describeError(recover.error.value)"
      />
      <p class="mt-5 text-muted">{{ t('recover.expiresIn', { when: fromNow(lookup.data.value.expires_at) }) }}</p>
    </template>
  </LinkPage>
</template>
