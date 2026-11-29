<script setup lang="ts">
import { useMutation, useQuery } from '@tanstack/vue-query'

import { identity } from '@/api/identity'
import AppMark from '@/components/app/AppMark.vue'
import LinkPage from '@/components/app/LinkPage.vue'
import Notice from '@/components/app/Notice.vue'
import Icon from '@/components/Icon.vue'
import { Avatar } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Skeleton } from '@/components/ui/skeleton'
import { useLinkToken } from '@/composables/useLinkToken'
import { useScope } from '@/composables/useScope'
import { useSession } from '@/composables/useSession'
import { describeError } from '@/lib/errors'
import { fromNow } from '@/lib/time'
import { createPasskey, deviceName, getPasskey } from '@/lib/webauthn'
import { useI18n } from '@/plugins/i18n'

const { t } = useI18n()
const router = useRouter()
const token = useLinkToken()
const { user, signedIn } = useSession()
const { choose } = useScope()

const lookup = useQuery({
  queryKey: ['invite', token],
  queryFn: () => identity.inviteLookup(token.value),
  enabled: computed(() => token.value !== ''),
  retry: false,
  staleTime: 0,
  gcTime: 0,
})
const preview = computed(() => lookup.data.value)
const linkProblem = computed(() =>
  token.value === ''
    ? t('errors.linkUnknown')
    : lookup.error.value && describeError(lookup.error.value, { not_found: 'errors.linkUnknown' })
)

const heading = computed(() => {
  const invite = preview.value
  if (invite?.project_name) return t('invite.joinProject', { project: invite.project_name })
  return invite?.invited_by ? t('invite.joinAsAdmin') : t('invite.joinInstance')
})

/** A word too long for the 64px title, such as a long project name, gets the 40px size instead. */
const longWord = computed(() => Math.max(...heading.value.split(' ').map((word) => word.length)) > 16)

const name = ref('')
const email = ref('')
watch(preview, (invite) => {
  if (invite?.email && !email.value) email.value = invite.email
})

function joined(projectId: string | null) {
  if (projectId) choose(projectId)
  void router.replace({ name: 'home' })
}

/** A new person: their passkey and account in one ceremony. */
const create = useMutation({
  mutationFn: async () => {
    const { challenge_id, options } = await identity.inviteStart({
      token: token.value,
      email: email.value.trim(),
      name: name.value.trim(),
    })
    const credential = await createPasskey(options)
    return identity.inviteFinish({ challenge_id, credential, passkey_name: deviceName() })
  },
  onSuccess: (me) => {
    signedIn(me)
    joined(null)
  },
})

/** Someone with an account, signed in already or signing in here, takes the invite. */
const accept = useMutation({
  mutationFn: async () => {
    if (!user.value) {
      const { challenge_id, options } = await identity.signInStart()
      const credential = await getPasskey(options)
      signedIn(await identity.signInFinish({ challenge_id, credential }))
    }
    return identity.inviteAccept(token.value)
  },
  onSuccess: ({ project_id }) => joined(project_id),
})

const failure = computed(() => {
  const error = create.error.value ?? accept.error.value
  return error ? describeError(error) : null
})
</script>

<template>
  <LinkPage>
    <template v-if="linkProblem">
      <h1 class="page-title mt-12">{{ t('invite.brokenTitle') }}</h1>
      <p class="mt-6 text-lg text-muted">{{ linkProblem }}</p>
      <Button
        as-child
        size="lg"
        class="mt-10"
      >
        <RouterLink :to="{ name: 'sign-in' }">{{ t('invite.toSignIn') }}</RouterLink>
      </Button>
    </template>

    <div
      v-else-if="!preview"
      class="mt-12 grid gap-4"
      aria-busy="true"
    >
      <Skeleton class="h-6 w-1/2" />
      <Skeleton class="h-16 w-full" />
      <Skeleton class="h-6 w-3/4" />
    </div>

    <template v-else>
      <div
        v-if="preview.invited_by"
        class="mt-12 flex items-center gap-3"
        aria-hidden="true"
      >
        <Avatar
          :name="preview.invited_by"
          size="lg"
        />
        <span class="w-10 border-t-2 border-dashed border-muted" />
        <span
          v-if="preview.project_name"
          class="grid size-control-lg place-items-center rounded-control bg-fill text-xl font-bold"
        >
          {{ preview.project_name.charAt(0).toUpperCase() }}
        </span>
        <AppMark
          v-else
          large
        />
      </div>
      <p
        v-if="preview.invited_by"
        class="mt-6 text-lg text-muted"
      >
        {{ t('invite.invitedBy', { name: preview.invited_by }) }}
      </p>
      <h1
        class="page-title break-words"
        :class="[preview.invited_by ? 'mt-2' : 'mt-12', longWord && 'sm:text-display']"
      >
        {{ heading }}
      </h1>
      <p class="mt-6 text-lg">{{ t(`invite.you.${preview.role}`) }}</p>

      <form
        v-if="!user"
        class="mt-10 grid gap-5"
        @submit.prevent="create.mutate()"
      >
        <div class="grid gap-2">
          <Label
            for="invite-name"
            class="text-base font-semibold"
          >
            {{ t('invite.name') }}
          </Label>
          <Input
            id="invite-name"
            v-model="name"
            autocomplete="name"
            required
            maxlength="64"
            class="h-14 text-base"
          />
        </div>
        <div class="grid gap-2">
          <Label
            for="invite-email"
            class="text-base font-semibold"
          >
            {{ t('invite.email') }}
          </Label>
          <Input
            id="invite-email"
            v-model="email"
            type="email"
            autocomplete="email"
            required
            maxlength="254"
            class="h-14 text-base"
          />
        </div>
        <Button
          type="submit"
          variant="accent"
          size="lg"
          class="mt-3 w-full"
          :loading="create.isPending.value"
        >
          <Icon name="lucide:fingerprint" />
          {{ t('invite.create') }}
        </Button>
      </form>

      <template v-else>
        <p class="mt-10 text-muted">{{ t('invite.signedInAs', { name: user.name }) }}</p>
        <Button
          variant="accent"
          size="lg"
          class="mt-4 w-full"
          :loading="accept.isPending.value"
          @click="accept.mutate()"
        >
          {{ preview.project_name ? t('invite.join', { project: preview.project_name }) : t('invite.joinAdmin') }}
        </Button>
      </template>

      <Notice
        v-if="failure"
        class="mt-4"
        :message="failure"
      />

      <p class="mt-5 text-muted">{{ t('invite.expiresIn', { when: fromNow(preview.expires_at) }) }}</p>
      <p
        v-if="!user"
        class="mt-8 text-muted"
      >
        {{ t('invite.haveAccount') }}
        <button
          type="button"
          class="cursor-pointer font-semibold text-primary underline-offset-4 hover:underline"
          :disabled="accept.isPending.value"
          @click="accept.mutate()"
        >
          {{ t('invite.signIn') }}
        </button>
      </p>
    </template>
  </LinkPage>
</template>
