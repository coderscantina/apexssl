<script setup lang="ts">
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'

import { admin, projects } from '@/api/projects'
import ConfirmDialog from '@/components/app/ConfirmDialog.vue'
import ListCard from '@/components/app/ListCard.vue'
import ListRow from '@/components/app/ListRow.vue'
import Notice from '@/components/app/Notice.vue'
import PageHeader from '@/components/app/PageHeader.vue'
import SettingsFrame from '@/components/app/SettingsFrame.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog'
import { EmptyState } from '@/components/ui/empty-state'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Skeleton } from '@/components/ui/skeleton'
import { useConfirm } from '@/composables/useConfirm'
import { projectsKey, useScope } from '@/composables/useScope'
import type { AdminProject } from '@/generated'
import { describeError } from '@/lib/errors'
import { useI18n } from '@/plugins/i18n'

const { t, tc } = useI18n()
const router = useRouter()
const queryClient = useQueryClient()
const { project: picked, choose } = useScope()

const list = useQuery({ queryKey: ['admin', 'projects'], queryFn: admin.projects, select: (page) => page.items })
const refresh = () =>
  Promise.all([
    queryClient.invalidateQueries({ queryKey: ['admin', 'projects'] }),
    queryClient.invalidateQueries({ queryKey: projectsKey }),
  ])

function open(project: Pick<AdminProject, 'id'>) {
  choose(project.id)
  void router.push({ name: 'members' })
}

const creating = ref(false)
const name = ref('')
const create = useMutation({
  mutationFn: () => projects.create(name.value.trim()),
  onSuccess: async (project) => {
    creating.value = false
    await refresh()
    open(project)
  },
})
function startCreate() {
  name.value = ''
  create.reset()
  creating.value = true
}

const removing = useConfirm<AdminProject>()
const remove = useMutation({
  mutationFn: (project: AdminProject) => projects.remove(project.id),
  onSuccess: (_, project) => {
    removing.open.value = false
    if (picked.value?.id === project.id) choose(null)
    void refresh()
  },
})
</script>

<template>
  <SettingsFrame>
    <PageHeader :title="t('adminProjects.title')">
      <Button
        variant="accent"
        size="lg"
        @click="startCreate"
      >
        <Icon name="lucide:plus" />
        {{ t('adminProjects.create') }}
      </Button>
    </PageHeader>

    <EmptyState
      v-if="list.data.value?.length === 0"
      class="mt-10"
      icon="lucide:folder"
      :title="t('adminProjects.empty')"
      :description="t('adminProjects.emptyBody')"
    />
    <ListCard
      v-else
      class="mt-10"
      :label="t('settings.projects')"
    >
      <template v-if="list.data.value">
        <ListRow
          v-for="project in list.data.value"
          :key="project.id"
          data-testid="project-row"
        >
          <div class="min-w-0 flex-1 basis-56">
            <p class="truncate text-xl leading-tight font-semibold">{{ project.name }}</p>
            <p class="text-muted">
              {{ project.owners.length ? t('adminProjects.ownedBy', { names: project.owners.join(', ') }) : t('adminProjects.noOwner') }}
            </p>
          </div>
          <p class="w-48 text-muted tabular-nums max-md:hidden">
            {{ tc('adminProjects.members', project.member_count) }}, {{ tc('projects.domains', project.domain_count) }}
          </p>
          <Button @click="open(project)">{{ t('adminProjects.open') }}</Button>
          <Button
            variant="ghost"
            size="icon"
            :aria-label="`${t('actions.remove')} ${project.name}`"
            @click="(remove.reset(), removing.ask(project))"
          >
            <Icon name="lucide:trash-2" />
          </Button>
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

    <Dialog v-model:open="creating">
      <DialogContent class="sm:max-w-xl">
        <DialogTitle class="pr-8 font-heading text-[2rem] leading-[1.1] font-extrabold">
          {{ t('adminProjects.createTitle') }}
        </DialogTitle>
        <DialogDescription class="text-base">{{ t('adminProjects.createdHint') }}</DialogDescription>
        <form
          class="grid gap-4"
          @submit.prevent="create.mutate()"
        >
          <div class="grid gap-2">
            <Label
              for="project-name"
              class="text-base font-semibold"
            >
              {{ t('adminProjects.name') }}
            </Label>
            <Input
              id="project-name"
              v-model="name"
              required
              maxlength="64"
              :placeholder="t('adminProjects.namePlaceholder')"
              class="h-14 text-base"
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
            {{ t('adminProjects.createButton') }}
          </Button>
        </form>
      </DialogContent>
    </Dialog>

    <ConfirmDialog
      v-model:open="removing.open.value"
      :title="t('adminProjects.removeTitle', { name: removing.target.value?.name ?? '' })"
      :body="t('adminProjects.removeBody')"
      :confirm="t('adminProjects.removeButton')"
      :loading="remove.isPending.value"
      :error="remove.error.value ? describeError(remove.error.value) : null"
      @confirm="removing.target.value && remove.mutate(removing.target.value)"
    />
  </SettingsFrame>
</template>
