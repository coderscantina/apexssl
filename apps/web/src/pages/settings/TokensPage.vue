<script setup lang="ts">
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'

import { projects } from '@/api/projects'
import ConfirmDialog from '@/components/app/ConfirmDialog.vue'
import LinkBox from '@/components/app/LinkBox.vue'
import ListCard from '@/components/app/ListCard.vue'
import ListRow from '@/components/app/ListRow.vue'
import Notice from '@/components/app/Notice.vue'
import PageHeader from '@/components/app/PageHeader.vue'
import RoleChoice from '@/components/app/RoleChoice.vue'
import SettingsFrame from '@/components/app/SettingsFrame.vue'
import Icon from '@/components/Icon.vue'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog'
import { EmptyState } from '@/components/ui/empty-state'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Skeleton } from '@/components/ui/skeleton'
import { useConfirm } from '@/composables/useConfirm'
import { useScope } from '@/composables/useScope'
import type { Token, TokenCreated, TokenRole } from '@/generated'
import { describeError } from '@/lib/errors'
import { formatDateTime, fromNow } from '@/lib/time'
import { useI18n } from '@/plugins/i18n'

const { t } = useI18n()
const queryClient = useQueryClient()
const { project, canManage } = useScope()
const projectId = computed(() => project.value?.id ?? '')
const key = computed(() => ['projects', projectId.value, 'tokens'])

const tokens = useQuery({
  queryKey: key,
  queryFn: () => projects.tokens(projectId.value),
  enabled: computed(() => projectId.value !== '' && canManage.value),
  select: (page) => page.items,
})

const creating = ref(false)
const name = ref('')
const role = ref<TokenRole>('editor')
const created = ref<TokenCreated | null>(null)
const create = useMutation({
  mutationFn: () => projects.createToken(projectId.value, { name: name.value.trim(), role: role.value }),
  onSuccess: (answer) => {
    created.value = answer
    void queryClient.invalidateQueries({ queryKey: key.value })
  },
})
function startCreate() {
  name.value = ''
  role.value = 'editor'
  created.value = null
  create.reset()
  creating.value = true
}

const revoking = useConfirm<Token>()
const revoke = useMutation({
  mutationFn: (token: Token) => projects.revokeToken(projectId.value, token.id),
  onSuccess: () => {
    revoking.open.value = false
    void queryClient.invalidateQueries({ queryKey: key.value })
  },
})
</script>

<template>
  <SettingsFrame
    project
    :fallback-title="t('settings.tokens')"
  >
    <PageHeader
      :title="t('tokens.title', { project: project?.name ?? '' })"
      :lead="t('tokens.lead')"
    >
      <Button
        variant="accent"
        size="lg"
        @click="startCreate"
      >
        <Icon name="lucide:plus" />
        {{ t('tokens.create') }}
      </Button>
    </PageHeader>

    <ListCard
      v-if="!tokens.data.value || tokens.data.value.length > 0"
      class="mt-10"
      :label="t('settings.tokens')"
    >
      <template v-if="tokens.data.value">
        <ListRow
          v-for="token in tokens.data.value"
          :key="token.id"
          data-testid="token-row"
        >
          <Icon
            name="lucide:key-square"
            size="24"
            class="shrink-0 text-muted"
          />
          <div class="min-w-0 flex-1 basis-56">
            <p class="flex flex-wrap items-center gap-2 text-xl leading-tight font-semibold">
              <span class="truncate">{{ token.name }}</span>
              <Badge size="sm">{{ t(`roles.${token.role}`) }}</Badge>
            </p>
            <p class="mt-1 flex flex-wrap gap-x-3 text-muted">
              <span class="font-mono text-primary select-all">{{ token.prefix }}…</span>
              <span :title="formatDateTime(token.created_at)">
                {{
                  token.created_by
                    ? t('tokens.meta', { by: token.created_by, when: fromNow(token.created_at) })
                    : t('tokens.metaRemoved', { when: fromNow(token.created_at) })
                }}
              </span>
            </p>
          </div>
          <p
            class="w-40 text-muted tabular-nums"
            :title="token.last_used_at ? formatDateTime(token.last_used_at) : undefined"
          >
            {{ token.last_used_at ? t('tokens.lastUsed', { when: fromNow(token.last_used_at) }) : t('tokens.neverUsed') }}
          </p>
          <Button
            variant="ghost"
            @click="(revoke.reset(), revoking.ask(token))"
          >
            {{ t('actions.revoke') }}
          </Button>
        </ListRow>
      </template>
      <ListRow
        v-else
        aria-hidden="true"
      >
        <Skeleton class="h-12 w-full" />
      </ListRow>
    </ListCard>
    <EmptyState
      v-else
      class="mt-10"
      icon="lucide:key-square"
      :title="t('tokens.empty')"
      :description="t('tokens.emptyBody')"
    />

    <Dialog v-model:open="creating">
      <DialogContent class="sm:max-w-xl">
        <DialogTitle class="pr-8 font-heading text-[2rem] leading-[1.1] font-extrabold">
          {{ created ? t('tokens.secretTitle') : t('tokens.create') }}
        </DialogTitle>
        <DialogDescription class="text-base">
          {{ created ? t('tokens.secretBody') : t('tokens.lead') }}
        </DialogDescription>
        <template v-if="created">
          <LinkBox
            :title="created.token.name"
            :value="created.secret"
          />
          <Button
            size="lg"
            class="w-full"
            @click="creating = false"
          >
            {{ t('tokens.done') }}
          </Button>
        </template>
        <form
          v-else
          class="grid gap-5"
          @submit.prevent="create.mutate()"
        >
          <div class="grid gap-2">
            <Label
              for="token-name"
              class="text-base font-semibold"
            >
              {{ t('tokens.name') }}
            </Label>
            <Input
              id="token-name"
              v-model="name"
              required
              maxlength="64"
              :placeholder="t('tokens.namePlaceholder')"
              class="h-14 text-base"
            />
          </div>
          <div class="grid gap-3">
            <p class="font-semibold select-none">{{ t('tokens.role') }}</p>
            <RoleChoice
              v-model="role"
              :roles="['viewer', 'editor']"
              :label="t('tokens.role')"
            />
          </div>
          <Notice
            v-if="create.error.value"
            :message="describeError(create.error.value)"
          />
          <Button
            type="submit"
            variant="accent"
            size="lg"
            class="w-full"
            :loading="create.isPending.value"
          >
            {{ t('tokens.create') }}
          </Button>
        </form>
      </DialogContent>
    </Dialog>

    <ConfirmDialog
      v-model:open="revoking.open.value"
      :title="t('tokens.revokeTitle', { name: revoking.target.value?.name ?? '' })"
      :body="t('tokens.revokeBody')"
      :confirm="t('actions.revoke')"
      :loading="revoke.isPending.value"
      :error="revoke.error.value ? describeError(revoke.error.value) : null"
      @confirm="revoking.target.value && revoke.mutate(revoking.target.value)"
    />
  </SettingsFrame>
</template>
