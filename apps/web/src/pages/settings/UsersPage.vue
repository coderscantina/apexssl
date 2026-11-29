<script setup lang="ts">
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'

import { admin } from '@/api/projects'
import ConfirmDialog from '@/components/app/ConfirmDialog.vue'
import LinkBox from '@/components/app/LinkBox.vue'
import ListCard from '@/components/app/ListCard.vue'
import ListRow from '@/components/app/ListRow.vue'
import Notice from '@/components/app/Notice.vue'
import PageHeader from '@/components/app/PageHeader.vue'
import SettingsFrame from '@/components/app/SettingsFrame.vue'
import Icon from '@/components/Icon.vue'
import { Avatar } from '@/components/ui/avatar'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { Input } from '@/components/ui/input'
import { Skeleton } from '@/components/ui/skeleton'
import { useConfirm } from '@/composables/useConfirm'
import { useSession } from '@/composables/useSession'
import type { AdminUser, InviteCreated, LinkCreated } from '@/generated'
import { describeError } from '@/lib/errors'
import { formatDateTime, fromNow } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

const { t, tc } = useI18n()
const queryClient = useQueryClient()
const { user: me } = useSession()

const users = useQuery({ queryKey: ['admin', 'users'], queryFn: admin.users, select: (page) => page.items })
const invites = useQuery({ queryKey: ['admin', 'invites'], queryFn: admin.invites, select: (page) => page.items })
const refresh = () => queryClient.invalidateQueries({ queryKey: ['admin'] })

const setAdmin = useMutation({
  mutationFn: (user: AdminUser) => admin.setAdmin(user.id, !user.is_admin),
  onSettled: refresh,
})

const recovery = ref<{ user: AdminUser; link: LinkCreated } | null>(null)
const recoveryOpen = ref(false)
const issueRecovery = useMutation({
  mutationFn: async (user: AdminUser) => ({ user, link: await admin.recoveryLink(user.id) }),
  onSuccess: (answer) => {
    recovery.value = answer
    recoveryOpen.value = true
  },
})

const removing = useConfirm<AdminUser>()
const remove = useMutation({
  mutationFn: (user: AdminUser) => admin.removeUser(user.id),
  onSuccess: () => {
    removing.open.value = false
    void refresh()
  },
})

const inviting = ref(false)
const inviteEmail = ref('')
const invited = ref<InviteCreated | null>(null)
const invite = useMutation({
  mutationFn: () => admin.createInvite(inviteEmail.value.trim() || undefined),
  onSuccess: (answer) => {
    invited.value = answer
    void refresh()
  },
})
function startInvite() {
  inviteEmail.value = ''
  invited.value = null
  invite.reset()
  inviting.value = true
}

const revokeInvite = useMutation({ mutationFn: admin.revokeInvite, onSettled: refresh })

const problem = computed(() => {
  const error = setAdmin.error.value ?? issueRecovery.error.value ?? revokeInvite.error.value
  return error ? describeError(error) : null
})

const memberships = (user: AdminUser) =>
  user.memberships.length === 0
    ? t('users.noProjects')
    : user.memberships.map((m) => `${m.project_name} (${t(`roles.${m.role}`)})`).join(', ')
</script>

<template>
  <SettingsFrame>
    <PageHeader :title="t('users.title')">
      <Button
        variant="accent"
        size="lg"
        @click="startInvite"
      >
        <Icon name="lucide:user-plus" />
        {{ t('users.inviteAdmin') }}
      </Button>
    </PageHeader>
    <Notice
      v-if="problem"
      class="mt-8"
      :message="problem"
    />

    <ListCard
      class="mt-10"
      :label="t('settings.users')"
    >
      <template v-if="users.data.value">
        <ListRow
          v-for="user in users.data.value"
          :key="user.id"
          data-testid="user-row"
        >
          <Avatar :name="user.name" />
          <div class="min-w-0 flex-1 basis-36">
            <p class="flex flex-wrap items-center gap-2 text-xl leading-tight font-semibold">
              <span class="truncate">{{ user.name }}</span>
              <span
                v-if="user.id === me?.id"
                class="text-base font-normal text-muted select-none"
              >
                {{ t('members.you') }}
              </span>
              <Badge
                v-if="user.is_admin"
                variant="accent-tint"
                size="sm"
              >
                {{ t('users.adminBadge') }}
              </Badge>
            </p>
            <p class="truncate text-muted">{{ user.email }}</p>
            <p class="mt-1 text-muted">{{ memberships(user) }}</p>
          </div>
          <div class="w-40 text-muted max-md:hidden">
            <p class="tabular-nums">{{ tc('users.passkeys', user.passkey_count) }}</p>
            <p :title="user.last_seen_at ? formatDateTime(user.last_seen_at) : undefined">
              {{ user.last_seen_at ? t('members.seen', { when: fromNow(user.last_seen_at) }) : t('members.neverSeen') }}
            </p>
          </div>
          <DropdownMenu>
            <DropdownMenuTrigger as-child>
              <Button
                variant="ghost"
                size="icon"
                :aria-label="t('users.actionsFor', { name: user.name })"
              >
                <Icon name="lucide:ellipsis" />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent
              align="end"
              class="w-64"
            >
              <DropdownMenuItem
                class="h-control-sm gap-3 px-3 text-base"
                @select="issueRecovery.mutate(user)"
              >
                <Icon name="lucide:life-buoy" />
                {{ t('users.recovery') }}
              </DropdownMenuItem>
              <DropdownMenuItem
                class="h-control-sm gap-3 px-3 text-base"
                @select="setAdmin.mutate(user)"
              >
                <Icon :name="user.is_admin ? 'lucide:shield-off' : 'lucide:shield'" />
                {{ user.is_admin ? t('users.dropAdmin') : t('users.makeAdmin') }}
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem
                class="h-control-sm gap-3 px-3 text-base text-problem-text"
                @select="(remove.reset(), removing.ask(user))"
              >
                <Icon name="lucide:user-x" />
                {{ t('users.removeUser') }}
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </ListRow>
      </template>
      <ListRow
        v-for="i in 3"
        v-else
        :key="i"
        aria-hidden="true"
      >
        <Skeleton class="h-12 w-full" />
      </ListRow>
    </ListCard>

    <template v-if="invites.data.value?.length">
      <h2 class="mt-14 text-[2rem] leading-none">{{ t('users.adminInvites') }}</h2>
      <ListCard class="mt-5">
        <ListRow
          v-for="item in invites.data.value"
          :key="item.id"
        >
          <div class="min-w-0 flex-1 basis-60">
            <p class="truncate text-xl leading-tight font-semibold">{{ item.email ?? t('members.anyone') }}</p>
            <p class="text-muted select-none">
              {{
                item.created_by
                  ? t('members.inviteMeta', { role: t('roles.admin'), by: item.created_by, when: fromNow(item.expires_at) })
                  : t('members.inviteMetaCli', { role: t('roles.admin'), when: fromNow(item.expires_at) })
              }}
            </p>
          </div>
          <Button
            variant="ghost"
            @click="revokeInvite.mutate(item.id)"
          >
            {{ t('members.cancelInvite') }}
          </Button>
        </ListRow>
      </ListCard>
    </template>

    <Dialog v-model:open="recoveryOpen">
      <DialogContent class="sm:max-w-xl">
        <DialogTitle class="pr-8 font-heading text-[2rem] leading-[1.1] font-extrabold">
          {{ t('users.recoveryTitle', { name: recovery?.user.name ?? '' }) }}
        </DialogTitle>
        <DialogDescription class="text-base">
          {{ t('users.recoveryBody', { name: recovery?.user.name ?? '' }) }}
        </DialogDescription>
        <LinkBox
          v-if="recovery"
          :title="recovery.user.email"
          :value="recovery.link.url"
          :hint="t('users.recoveryExpires', { when: formatDateTime(recovery.link.expires_at) })"
        />
      </DialogContent>
    </Dialog>

    <Dialog v-model:open="inviting">
      <DialogContent class="sm:max-w-xl">
        <DialogTitle class="pr-8 font-heading text-[2rem] leading-[1.1] font-extrabold">
          {{ t('users.adminInviteTitle') }}
        </DialogTitle>
        <DialogDescription class="text-base">{{ t('users.adminInviteBody') }}</DialogDescription>
        <form
          class="grid gap-4"
          @submit.prevent="invite.mutate()"
        >
          <label
            for="admin-invite-email"
            class="font-semibold"
          >
            {{ t('inviteSheet.email') }}
            <span class="font-normal text-muted">{{ t('inviteSheet.emailHint') }}</span>
          </label>
          <Input
            id="admin-invite-email"
            v-model="inviteEmail"
            type="email"
            maxlength="254"
            placeholder="name@example.com"
            class="h-14 text-base"
          />
          <Notice
            v-if="invite.error.value"
            :message="describeError(invite.error.value)"
          />
          <Button
            type="submit"
            variant="accent"
            size="lg"
            class="w-full"
            :loading="invite.isPending.value"
          >
            <Icon name="lucide:link" />
            {{ t('inviteSheet.create') }}
          </Button>
        </form>
        <LinkBox
          v-if="invited"
          :title="t('inviteSheet.send')"
          :value="invited.url"
          :hint="
            t('inviteSheet.worksOnce', {
              days: Math.round((invited.invite.expires_at - invited.invite.created_at) / 86_400_000),
            })
          "
        />
      </DialogContent>
    </Dialog>

    <ConfirmDialog
      v-model:open="removing.open.value"
      :title="t('users.removeTitle', { name: removing.target.value?.name ?? '' })"
      :body="t('users.removeBody')"
      :confirm="t('users.removeUser')"
      :loading="remove.isPending.value"
      :error="remove.error.value ? describeError(remove.error.value) : null"
      @confirm="removing.target.value && remove.mutate(removing.target.value)"
    />
  </SettingsFrame>
</template>
