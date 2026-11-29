<script setup lang="ts">
import { useMutation, useQueryClient } from '@tanstack/vue-query'

import { projects } from '@/api/projects'
import LinkBox from '@/components/app/LinkBox.vue'
import Notice from '@/components/app/Notice.vue'
import RoleChoice from '@/components/app/RoleChoice.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Sheet, SheetContent, SheetDescription, SheetTitle } from '@/components/ui/sheet'
import type { InviteCreated, ProjectInviteRole } from '@/generated'
import { describeError } from '@/lib/errors'
import { useI18n } from '@/plugins/i18n'

/** "Invite someone": pick what they can do, note who it's for, get a link that works once. */
const props = defineProps<{ projectId: string }>()
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const queryClient = useQueryClient()

const roles = ['viewer', 'editor', 'owner'] as const
const role = ref<ProjectInviteRole>('editor')
const email = ref('')
const created = ref<InviteCreated | null>(null)

const create = useMutation({
  mutationFn: () => projects.createInvite(props.projectId, { role: role.value, email: email.value.trim() || undefined }),
  onSuccess: (answer) => {
    created.value = answer
    void queryClient.invalidateQueries({ queryKey: ['projects', props.projectId, 'invites'] })
  },
})

const days = computed(() =>
  created.value ? Math.round((created.value.invite.expires_at - created.value.invite.created_at) / 86_400_000) : 0
)

function reset() {
  created.value = null
  email.value = ''
  create.reset()
}

watch(open, (isOpen) => {
  if (isOpen) reset()
})
</script>

<template>
  <Sheet v-model:open="open">
    <SheetContent class="flex flex-col gap-0 overflow-y-auto px-6 pt-7 pb-8 sm:px-8">
      <SheetTitle class="pr-10 font-heading text-[2rem] leading-[1.1] font-extrabold">{{ t('inviteSheet.title') }}</SheetTitle>
      <SheetDescription class="sr-only">{{ t('inviteSheet.what') }}</SheetDescription>

      <form
        class="mt-6"
        @submit.prevent="create.mutate()"
      >
        <p class="mb-3 font-semibold select-none">{{ t('inviteSheet.what') }}</p>
        <RoleChoice
          v-model="role"
          :roles="roles"
          :label="t('inviteSheet.what')"
        />
        <label
          for="invite-email"
          class="mt-6 block font-semibold"
        >
          {{ t('inviteSheet.email') }}
          <span class="font-normal text-muted">{{ t('inviteSheet.emailHint') }}</span>
        </label>
        <Input
          id="invite-email"
          v-model="email"
          type="email"
          maxlength="254"
          placeholder="name@example.com"
          class="mt-2 h-14 text-base"
        />
        <Button
          type="submit"
          variant="accent"
          size="lg"
          class="mt-5 w-full"
          :loading="create.isPending.value"
        >
          <Icon name="lucide:link" />
          {{ t('inviteSheet.create') }}
        </Button>
      </form>

      <Notice
        v-if="create.error.value"
        class="mt-4"
        :message="describeError(create.error.value)"
      />

      <LinkBox
        v-if="created"
        class="mt-6"
        :title="t('inviteSheet.send')"
        :value="created.url"
        :hint="t('inviteSheet.worksOnce', { days })"
      />
    </SheetContent>
  </Sheet>
</template>
