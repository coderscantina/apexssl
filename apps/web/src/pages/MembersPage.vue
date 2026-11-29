<script setup lang="ts">
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'

import { projects } from '@/api/projects'
import ConfirmDialog from '@/components/app/ConfirmDialog.vue'
import InviteSheet from '@/components/app/InviteSheet.vue'
import ListCard from '@/components/app/ListCard.vue'
import ListRow from '@/components/app/ListRow.vue'
import Notice from '@/components/app/Notice.vue'
import PageHeader from '@/components/app/PageHeader.vue'
import PickProject from '@/components/app/PickProject.vue'
import Icon from '@/components/Icon.vue'
import { Avatar } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { EmptyState } from '@/components/ui/empty-state'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { useConfirm } from '@/composables/useConfirm'
import { useScope } from '@/composables/useScope'
import { useSession } from '@/composables/useSession'
import type { Member, Role } from '@/generated'
import { describeError } from '@/lib/errors'
import { fromNow } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

const { t } = useI18n()
const queryClient = useQueryClient()
const { user } = useSession()
const { project, canManage, isLoading: projectsLoading } = useScope()
const projectId = computed(() => project.value?.id ?? null)
const ready = computed(() => projectId.value !== null && canManage.value)

const members = useQuery({
  queryKey: computed(() => ['projects', projectId.value, 'members']),
  queryFn: () => projects.members(projectId.value ?? ''),
  enabled: ready,
  select: (page) => page.items,
})
const invites = useQuery({
  queryKey: computed(() => ['projects', projectId.value, 'invites']),
  queryFn: () => projects.invites(projectId.value ?? ''),
  enabled: ready,
  select: (page) => page.items,
})

const roles: readonly Role[] = ['viewer', 'editor', 'owner']
const isRole = (value: unknown): value is Role => roles.some((role) => role === value)

const refresh = () => queryClient.invalidateQueries({ queryKey: ['projects', projectId.value] })

const changeRole = useMutation({
  mutationFn: ({ member, role }: { member: Member; role: Role }) =>
    projects.updateMember(projectId.value ?? '', member.user_id, role),
  onSettled: refresh,
})

const removing = useConfirm<Member>()
const remove = useMutation({
  mutationFn: (member: Member) => projects.removeMember(projectId.value ?? '', member.user_id),
  onSuccess: () => {
    removing.open.value = false
    void refresh()
  },
})
function askRemove(member: Member) {
  remove.reset()
  removing.ask(member)
}

const revokeInvite = useMutation({
  mutationFn: (inviteId: string) => projects.revokeInvite(projectId.value ?? '', inviteId),
  onSettled: refresh,
})

const inviting = ref(false)

function seen(member: Member): string {
  if (member.last_seen_at === null) return t('members.neverSeen')
  return Date.now() - member.last_seen_at < 5 * 60_000
    ? t('members.hereNow')
    : t('members.seen', { when: fromNow(member.last_seen_at) })
}
</script>

<template>
  <div v-if="project === null && !projectsLoading">
    <h1 class="page-title">{{ t('nav.members') }}</h1>
    <PickProject />
  </div>

  <div v-else-if="project && !canManage">
    <h1 class="page-title">{{ t('members.title', { project: project.name }) }}</h1>
    <EmptyState
      class="mt-10"
      icon="lucide:lock"
      :title="t('members.noAccessTitle')"
      :description="t('members.noAccessBody', { project: project.name })"
    />
  </div>

  <div v-else-if="project">
    <PageHeader :title="t('members.title', { project: project.name })">
      <Button
        variant="accent"
        size="lg"
        @click="inviting = true"
      >
        <Icon name="lucide:user-plus" />
        {{ t('members.invite') }}
      </Button>
    </PageHeader>

    <Notice
      v-if="changeRole.error.value || revokeInvite.error.value"
      class="mt-8"
      :message="describeError(changeRole.error.value ?? revokeInvite.error.value)"
    />

    <ListCard
      class="mt-10"
      :label="t('nav.members')"
    >
      <template v-if="members.data.value">
        <ListRow
          v-for="member in members.data.value"
          :key="member.user_id"
          data-testid="member-row"
        >
          <Avatar :name="member.name" />
          <div class="min-w-0 flex-1 basis-48">
            <p class="flex items-baseline gap-2 text-xl leading-tight font-semibold">
              <span class="truncate">{{ member.name }}</span>
              <span
                v-if="member.user_id === user?.id"
                class="shrink-0 text-base font-normal text-muted select-none"
              >
                {{ t('members.you') }}
              </span>
            </p>
            <p class="truncate text-muted">{{ member.email }}</p>
          </div>
          <p class="w-36 text-muted select-none max-md:hidden">{{ seen(member) }}</p>
          <Select
            :model-value="member.role"
            @update:model-value="(role) => isRole(role) && changeRole.mutate({ member, role })"
          >
            <SelectTrigger
              class="w-36 bg-fill text-base"
              :aria-label="t('members.roleOf', { name: member.name })"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="role in roles"
                :key="role"
                :value="role"
                class="text-base"
              >
                {{ t(`roles.${role}`) }}
              </SelectItem>
            </SelectContent>
          </Select>
          <Button
            variant="ghost"
            size="icon"
            :aria-label="`${t('actions.remove')} ${member.name}`"
            @click="askRemove(member)"
          >
            <Icon name="lucide:user-minus" />
          </Button>
        </ListRow>
      </template>
      <ListRow
        v-for="i in 3"
        v-else
        :key="i"
        aria-hidden="true"
      >
        <Skeleton class="size-control rounded-full" />
        <div class="grid flex-1 gap-2">
          <Skeleton class="h-5 w-48" />
          <Skeleton class="h-4 w-64" />
        </div>
      </ListRow>
    </ListCard>

    <template v-if="invites.data.value?.length">
      <h2 class="mt-14 text-[2rem] leading-none">{{ t('members.waiting') }}</h2>
      <ListCard
        class="mt-5"
        :label="t('members.waiting')"
      >
        <ListRow
          v-for="invite in invites.data.value"
          :key="invite.id"
          data-testid="invite-row"
        >
          <div class="min-w-0 flex-1 basis-60">
            <p class="truncate text-xl leading-tight font-semibold">{{ invite.email ?? t('members.anyone') }}</p>
            <p class="text-muted select-none">
              {{
                invite.created_by
                  ? t('members.inviteMeta', {
                      role: t(`roles.${invite.role}`),
                      by: invite.created_by,
                      when: fromNow(invite.expires_at),
                    })
                  : t('members.inviteMetaCli', { role: t(`roles.${invite.role}`), when: fromNow(invite.expires_at) })
              }}
            </p>
          </div>
          <Button
            variant="ghost"
            :loading="revokeInvite.isPending.value && revokeInvite.variables.value === invite.id"
            @click="revokeInvite.mutate(invite.id)"
          >
            {{ t('members.cancelInvite') }}
          </Button>
        </ListRow>
      </ListCard>
    </template>

    <InviteSheet
      v-model:open="inviting"
      :project-id="project.id"
    />
    <ConfirmDialog
      v-model:open="removing.open.value"
      :title="t('members.removeTitle', { name: removing.target.value?.name ?? '', project: project.name })"
      :body="t('members.removeBody')"
      :confirm="t('actions.remove')"
      :loading="remove.isPending.value"
      :error="remove.error.value ? describeError(remove.error.value) : null"
      @confirm="removing.target.value && remove.mutate(removing.target.value)"
    />
  </div>
</template>
