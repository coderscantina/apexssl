<script setup lang="ts">
import { useMutation, useQueryClient } from '@tanstack/vue-query'

import { domains } from '@/api/redirects'
import ConfirmDialog from '@/components/app/ConfirmDialog.vue'
import FieldError from '@/components/app/FieldError.vue'
import MoveSheetA from '@/components/domains/MoveSheetA.vue'
import MoveSheetB from '@/components/domains/MoveSheetB.vue'
import Notice from '@/components/app/Notice.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { Switch } from '@/components/ui/switch'
import { domainsKey, useDomain, useRoleIn } from '@/composables/useDomains'
import { useSession } from '@/composables/useSession'
import type { Domain, DomainUpdate } from '@/generated'
import { describeError, fieldOf } from '@/lib/errors'
import { useReviewVariant } from '@/lib/reviewVariant'
import { useI18n } from '@/plugins/i18n'

/** Where a domain's visitors go without a rule, how, and removing the domain. */
const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const queryClient = useQueryClient()
const id = computed(() => String(route.params.id))
const query = useDomain(id)
const domain = computed(() => query.data.value)
const { canEdit, canOwn } = useRoleIn(() => domain.value?.project_id)
const { isAdmin } = useSession()
const moving = ref(false)
const variant = useReviewVariant()

const statuses = [301, 302, 307, 308] as const
type Status = (typeof statuses)[number]
const isStatus = (value: unknown): value is Status => statuses.some((status) => status === value)

/** The form starts from the domain as loaded and keeps its edits across the 10 s refreshes. */
const form = reactive({ target: '', status: 301 as Status, keepPath: false, keepQuery: false, www: true })
function reset(from: Domain) {
  Object.assign(form, {
    target: from.default_target,
    status: from.default_status,
    keepPath: from.default_keep_path,
    keepQuery: from.default_keep_query,
    www: from.include_www,
  })
}
watch(() => domain.value?.id, () => domain.value && reset(domain.value), { immediate: true })

const changes = computed<DomainUpdate>(() => {
  const saved = domain.value
  if (!saved) return {}
  return {
    ...(form.target.trim() !== saved.default_target && { default_target: form.target.trim() }),
    ...(form.status !== saved.default_status && { default_status: form.status }),
    ...(form.keepPath !== saved.default_keep_path && { default_keep_path: form.keepPath }),
    ...(form.keepQuery !== saved.default_keep_query && { default_keep_query: form.keepQuery }),
    ...(form.www !== saved.include_www && { include_www: form.www }),
  }
})
const dirty = computed(() => Object.keys(changes.value).length > 0)

const save = useMutation({
  mutationFn: () => domains.update(id.value, changes.value),
  onSuccess: (answer) => {
    queryClient.setQueryData([...domainsKey, 'one', id.value], answer)
    reset(answer)
    void queryClient.invalidateQueries({ queryKey: [...domainsKey, 'list'] })
  },
})
const field = computed(() => fieldOf(save.error.value))
const errorOn = (name: string) => (field.value === name ? describeError(save.error.value) : null)

const removing = ref(false)
const remove = useMutation({
  mutationFn: () => domains.remove(id.value),
  onSuccess: async () => {
    removing.value = false
    queryClient.removeQueries({ queryKey: [...domainsKey, 'one', id.value] })
    await queryClient.invalidateQueries({ queryKey: domainsKey })
    await router.replace({ name: 'domains' })
  },
})
</script>

<template>
  <div class="mx-auto max-w-3xl">
    <RouterLink
      :to="domain ? { name: 'domain', params: { id: domain.id } } : { name: 'domains' }"
      class="inline-flex items-center gap-2 font-semibold text-muted hover:text-primary"
    >
      <Icon name="lucide:arrow-left" />
      {{ domain?.name ?? t('domain.back') }}
    </RouterLink>

    <Skeleton
      v-if="!domain"
      class="mt-10 h-16 w-3/4"
    />
    <template v-else>
      <h1 class="page-title mt-10 break-words">{{ t('domainSettings.title', { domain: domain.name }) }}</h1>
      <p
        v-if="!canEdit"
        class="mt-4 text-lg text-muted"
      >
        {{ t('domainSettings.readOnly') }}
      </p>

      <form
        class="mt-10 grid gap-7 rounded-panel border border-hairline bg-card p-5 sm:p-7"
        @submit.prevent="save.mutate()"
      >
        <div>
          <label
            for="settings-target"
            class="block font-semibold"
          >
            {{ t('domainSettings.target') }}
          </label>
          <Input
            id="settings-target"
            v-model="form.target"
            required
            type="url"
            maxlength="2048"
            :readonly="!canEdit"
            :aria-invalid="errorOn('default_target') !== null || undefined"
            class="mt-2 h-14 font-mono text-lg"
          />
          <FieldError :message="errorOn('default_target')" />
        </div>
        <div>
          <label
            for="settings-status"
            class="block font-semibold"
          >
            {{ t('domainSettings.status') }}
          </label>
          <Select
            :model-value="form.status"
            :disabled="!canEdit"
            @update:model-value="(value) => isStatus(value) && (form.status = value)"
          >
            <SelectTrigger
              id="settings-status"
              class="mt-2 h-14 w-full bg-surface text-base sm:max-w-sm"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="status in statuses"
                :key="status"
                :value="status"
                class="text-base"
              >
                {{ t(`domainSettings.statuses.${status}`) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
        <label class="flex cursor-pointer items-start gap-4">
          <Switch
            v-model="form.keepPath"
            :disabled="!canEdit"
            class="mt-0.5"
          />
          <span>
            <span class="block font-semibold">{{ t('domainSettings.keepPath') }}</span>
            <span class="block text-muted">{{ t('domainSettings.keepPathHint') }}</span>
            <FieldError :message="errorOn('default_keep_path')" />
          </span>
        </label>
        <label class="flex cursor-pointer items-start gap-4">
          <Switch
            v-model="form.keepQuery"
            :disabled="!canEdit"
            class="mt-0.5"
          />
          <span>
            <span class="block font-semibold">{{ t('domainSettings.keepQuery') }}</span>
            <span class="block text-muted">{{ t('domainSettings.keepQueryHint') }}</span>
          </span>
        </label>
        <label class="flex cursor-pointer items-start gap-4">
          <Switch
            v-model="form.www"
            :disabled="!canOwn"
            class="mt-0.5"
          />
          <span>
            <span class="block font-semibold">{{ t('domainSettings.www', { domain: domain.name }) }}</span>
            <span
              v-if="canEdit && !canOwn"
              class="block text-muted"
            >
              {{ t('domainSettings.ownersOnly') }}
            </span>
            <FieldError :message="errorOn('include_www')" />
          </span>
        </label>
        <Notice
          v-if="save.error.value && field === null"
          :message="describeError(save.error.value)"
        />
        <div
          v-if="canEdit"
          class="flex items-center gap-3"
        >
          <Button
            type="submit"
            variant="accent"
            size="lg"
            :disabled="!dirty"
            :loading="save.isPending.value"
          >
            {{ t('actions.save') }}
          </Button>
          <span
            v-if="save.isSuccess.value && !dirty"
            class="flex items-center gap-1.5 text-muted"
          >
            <Icon name="lucide:check" />
            {{ t('actions.saved') }}
          </span>
        </div>
      </form>

      <section
        v-if="isAdmin"
        class="mt-10 flex flex-wrap items-center justify-between gap-4 rounded-panel border border-hairline p-5 sm:p-7"
      >
        <div class="min-w-0 basis-80">
          <h2 class="text-title">{{ t('move.section') }}</h2>
          <p class="mt-1 text-muted">{{ t('move.sectionLead', { domain: domain.name }) }}</p>
        </div>
        <Button
          data-testid="move-open"
          @click="moving = true"
        >
          <Icon name="lucide:arrow-right-left" />
          {{ t('move.button') }}
        </Button>
      </section>
      <MoveSheetB
        v-if="isAdmin && variant === 'b'"
        v-model:open="moving"
        :domain="domain"
      />
      <MoveSheetA
        v-else-if="isAdmin"
        v-model:open="moving"
        :domain="domain"
      />

      <section
        v-if="canOwn"
        class="mt-10 flex flex-wrap items-center justify-between gap-4 rounded-panel border border-hairline p-5 sm:p-7"
      >
        <div class="min-w-0 basis-80">
          <h2 class="text-title break-words">{{ t('domainSettings.removeTitle', { domain: domain.name }) }}</h2>
          <p class="mt-1 text-muted">{{ t('domainSettings.removeLead') }}</p>
        </div>
        <Button
          variant="problem"
          @click="(remove.reset(), (removing = true))"
        >
          <Icon name="lucide:trash-2" />
          {{ t('actions.remove') }}
        </Button>
      </section>

      <ConfirmDialog
        v-model:open="removing"
        :title="t('domainSettings.removeConfirm', { domain: domain.name })"
        :body="t('domainSettings.removeBody')"
        :confirm="t('domainSettings.removeButton', { domain: domain.name })"
        :loading="remove.isPending.value"
        :error="remove.error.value ? describeError(remove.error.value) : null"
        @confirm="remove.mutate()"
      />
    </template>
  </div>
</template>
