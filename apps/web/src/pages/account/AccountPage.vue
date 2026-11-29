<script setup lang="ts">
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'

import { identity } from '@/api/identity'
import ConfirmDialog from '@/components/app/ConfirmDialog.vue'
import InlineName from '@/components/app/InlineName.vue'
import ListRow from '@/components/app/ListRow.vue'
import Notice from '@/components/app/Notice.vue'
import PageHeader from '@/components/app/PageHeader.vue'
import SubNav from '@/components/app/SubNav.vue'
import Icon from '@/components/Icon.vue'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Panel } from '@/components/ui/panel'
import { Skeleton } from '@/components/ui/skeleton'
import { useConfirm } from '@/composables/useConfirm'
import type { Passkey } from '@/generated'
import { describeError } from '@/lib/errors'
import { accountPages } from '@/lib/navigation'
import { formatDateTime, fromNow } from '@/lib/time'
import { createPasskey, deviceName } from '@/lib/webauthn'
import { useI18n } from '@/plugins/i18n'

const { t } = useI18n()
const queryClient = useQueryClient()

const passkeys = useQuery({ queryKey: ['passkeys'], queryFn: identity.passkeys, select: (page) => page.items })
const sessions = useQuery({ queryKey: ['sessions'], queryFn: identity.sessions, select: (page) => page.items })
const refresh = () =>
  Promise.all([
    queryClient.invalidateQueries({ queryKey: ['passkeys'] }),
    queryClient.invalidateQueries({ queryKey: ['sessions'] }),
  ])

const onlyOne = computed(() => passkeys.data.value?.length === 1)

/** "Mac", or "Mac 2" when a passkey already has that name. */
function newName(): string {
  const device = deviceName()
  const names = new Set(passkeys.data.value?.map(({ name }) => name))
  if (!names.has(device)) return device
  let n = 2
  while (names.has(t('account.newPasskeyName', { device, count: n }))) n++
  return t('account.newPasskeyName', { device, count: n })
}

const add = useMutation({
  mutationFn: async () => {
    const { challenge_id, options } = await identity.passkeyStart()
    const credential = await createPasskey(options)
    return identity.passkeyFinish({ challenge_id, credential, name: newName() })
  },
  onSuccess: (passkey) => {
    renaming.value = passkey.id
    void refresh()
  },
})

const renaming = ref<string | null>(null)
const rename = useMutation({
  mutationFn: ({ id, name }: { id: string; name: string }) => identity.renamePasskey(id, name),
  onSettled: refresh,
})

const removing = useConfirm<Passkey>()
const remove = useMutation({
  mutationFn: (passkey: Passkey) => identity.removePasskey(passkey.id),
  onSuccess: () => {
    removing.open.value = false
    void refresh()
  },
})

const revoke = useMutation({
  mutationFn: identity.revokeSession,
  onSettled: refresh,
})

const problem = computed(() => {
  const error = add.error.value ?? rename.error.value ?? revoke.error.value
  return error ? describeError(error) : null
})
</script>

<template>
  <div>
    <SubNav
      label="nav.account"
      :pages="accountPages"
    />
    <PageHeader
      class="mt-8"
      :title="t('account.title')"
    />
    <Notice
      v-if="problem"
      class="mt-8"
      :message="problem"
    />

    <Panel
      flush
      class="mt-10"
      :title="t('account.passkeys')"
    >
      <template #actions>
        <Button
          size="sm"
          :loading="add.isPending.value"
          @click="add.mutate()"
        >
          <Icon name="lucide:plus" />
          {{ t('account.addPasskey') }}
        </Button>
      </template>
      <ul class="divide-y divide-hairline border-t border-hairline">
        <template v-if="passkeys.data.value">
          <ListRow
            v-for="passkey in passkeys.data.value"
            :key="passkey.id"
            data-testid="passkey-row"
          >
            <Icon
              name="lucide:key-round"
              size="24"
              class="shrink-0 text-muted"
            />
            <div class="min-w-0 flex-1 basis-48">
              <InlineName
                :name="passkey.name"
                :label="t('account.passkeyName')"
                :editing="renaming === passkey.id"
                @update:editing="(open) => (renaming = open ? passkey.id : null)"
                @rename="(name) => rename.mutate({ id: passkey.id, name })"
              />
              <p class="text-muted">
                {{
                  passkey.last_used_at
                    ? t('account.passkeyMeta', { added: fromNow(passkey.created_at), used: fromNow(passkey.last_used_at) })
                    : t('account.passkeyMetaUnused', { added: fromNow(passkey.created_at) })
                }}
              </p>
            </div>
            <Button
              variant="ghost"
              @click="renaming = passkey.id"
            >
              {{ t('actions.rename') }}
            </Button>
            <Button
              v-if="!onlyOne"
              variant="ghost"
              @click="(remove.reset(), removing.ask(passkey))"
            >
              {{ t('actions.remove') }}
            </Button>
          </ListRow>
        </template>
        <ListRow
          v-else
          aria-hidden="true"
        >
          <Skeleton class="h-12 w-full" />
        </ListRow>
      </ul>
      <p
        v-if="onlyOne"
        class="border-t border-hairline px-5 py-4 text-muted sm:px-7"
      >
        {{ t('account.lastPasskey') }}
      </p>
    </Panel>

    <Panel
      flush
      class="mt-8"
      :title="t('account.sessions')"
    >
      <ul class="divide-y divide-hairline border-t border-hairline">
        <template v-if="sessions.data.value">
          <ListRow
            v-for="session in sessions.data.value"
            :key="session.id"
          >
            <Icon
              name="lucide:monitor-smartphone"
              size="24"
              class="shrink-0 text-muted"
            />
            <div class="min-w-0 flex-1 basis-48">
              <p class="flex flex-wrap items-center gap-2 text-xl leading-tight font-semibold">
                {{ session.passkey_name }}
                <Badge
                  v-if="session.current"
                  variant="accent-tint"
                  size="sm"
                >
                  {{ t('account.thisBrowser') }}
                </Badge>
              </p>
              <p
                class="text-muted"
                :title="formatDateTime(session.created_at)"
              >
                {{ t('account.sessionMeta', { created: fromNow(session.created_at), seen: fromNow(session.last_seen_at) }) }}
              </p>
            </div>
            <Button
              v-if="!session.current"
              variant="ghost"
              :loading="revoke.isPending.value && revoke.variables.value === session.id"
              @click="revoke.mutate(session.id)"
            >
              {{ t('account.endSession') }}
            </Button>
          </ListRow>
        </template>
        <ListRow
          v-else
          aria-hidden="true"
        >
          <Skeleton class="h-12 w-full" />
        </ListRow>
      </ul>
    </Panel>

    <ConfirmDialog
      v-model:open="removing.open.value"
      :title="t('account.removePasskeyTitle', { name: removing.target.value?.name ?? '' })"
      :body="t('account.removePasskeyBody')"
      :confirm="t('actions.remove')"
      :loading="remove.isPending.value"
      :error="remove.error.value ? describeError(remove.error.value) : null"
      @confirm="removing.target.value && remove.mutate(removing.target.value)"
    />
  </div>
</template>
