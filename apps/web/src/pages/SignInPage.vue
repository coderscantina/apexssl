<script setup lang="ts">
import { useMutation } from '@tanstack/vue-query'

import { identity } from '@/api/identity'
import LinkPage from '@/components/app/LinkPage.vue'
import Notice from '@/components/app/Notice.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { useSession } from '@/composables/useSession'
import { describeError } from '@/lib/errors'
import { isLocalPath } from '@/lib/guard'
import { getPasskey } from '@/lib/webauthn'
import { useI18n } from '@/plugins/i18n'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const { signedIn } = useSession()

const signIn = useMutation({
  mutationFn: async () => {
    const { challenge_id, options } = await identity.signInStart()
    const credential = await getPasskey(options)
    return identity.signInFinish({ challenge_id, credential })
  },
  onSuccess: (me) => {
    signedIn(me)
    void router.replace(isLocalPath(route.query.next) ? route.query.next : { name: 'home' })
  },
})
</script>

<template>
  <LinkPage>
    <h1 class="page-title mt-12">{{ t('signIn.title') }}</h1>
    <p class="mt-6 text-lg text-muted">{{ t('signIn.lead') }}</p>
    <Button
      variant="accent"
      size="lg"
      class="mt-10 w-full"
      :loading="signIn.isPending.value"
      @click="signIn.mutate()"
    >
      <Icon name="lucide:fingerprint" />
      {{ t('signIn.button') }}
    </Button>
    <Notice
      v-if="signIn.error.value"
      class="mt-4"
      :message="describeError(signIn.error.value)"
    />
    <p class="mt-10 text-muted">{{ t('signIn.newHere') }}</p>
  </LinkPage>
</template>
