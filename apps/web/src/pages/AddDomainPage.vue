<script setup lang="ts">
import { useMutation, useQueryClient } from '@tanstack/vue-query'

import { domains } from '@/api/redirects'
import FieldError from '@/components/app/FieldError.vue'
import Notice from '@/components/app/Notice.vue'
import StepBar from '@/components/domains/StepBar.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'
import { domainsKey } from '@/composables/useDomains'
import { useScope } from '@/composables/useScope'
import { describeError, fieldOf } from '@/lib/errors'
import { atLeast } from '@/lib/roles'
import { useI18n } from '@/plugins/i18n'

/** Step one of onboarding: the name, where its visitors go, and the project it belongs to. */
const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const queryClient = useQueryClient()
const { projects, project } = useScope()

const owned = computed(() => projects.value.filter((item) => atLeast(item.role, 'manager')))
const name = ref(typeof route.query.name === 'string' ? route.query.name : '')
const target = ref('')
const includeWww = ref(true)
const projectId = ref<string>(atLeast(project.value?.role, 'manager') ? project.value?.id ?? '' : '')
watch(
  owned,
  (list) => {
    if (!list.some((item) => item.id === projectId.value)) projectId.value = list[0]?.id ?? ''
  },
  { immediate: true }
)

const create = useMutation({
  mutationFn: () =>
    domains.create(projectId.value, {
      name: name.value.trim(),
      default_target: target.value.trim(),
      include_www: includeWww.value,
    }),
  onSuccess: async (answer) => {
    await queryClient.invalidateQueries({ queryKey: domainsKey })
    if (answer.domain) await router.replace({ name: 'domain', params: { id: answer.domain.id } })
    else if (answer.transfer)
      await router.replace({ name: 'transfer', params: { projectId: projectId.value, id: answer.transfer.id } })
  },
})

const field = computed(() =>
  fieldOf(create.error.value, { domain_exists: 'name', domain_conflict: 'name', rule_exists: 'default_target' })
)
const errorOn = (name: string) => (field.value === name ? describeError(create.error.value) : null)
</script>

<template>
  <div class="mx-auto max-w-3xl">
    <RouterLink
      :to="{ name: 'domains' }"
      class="inline-flex items-center gap-2 font-semibold text-muted hover:text-primary"
    >
      <Icon name="lucide:arrow-left" />
      {{ t('domain.back') }}
    </RouterLink>
    <StepBar
      :current="0"
      class="mt-8"
    />
    <h1 class="page-title mt-12">{{ t('addDomain.title') }}</h1>
    <p class="mt-4 max-w-prose text-lg text-muted">{{ t('addDomain.lead') }}</p>

    <form
      class="mt-10 grid gap-7 rounded-panel border border-hairline bg-card p-5 sm:p-7"
      @submit.prevent="create.mutate()"
    >
      <div>
        <label
          for="domain-name"
          class="block font-semibold"
        >
          {{ t('addDomain.name') }}
        </label>
        <Input
          id="domain-name"
          v-model="name"
          required
          maxlength="253"
          autocapitalize="off"
          spellcheck="false"
          placeholder="example.com"
          :aria-invalid="errorOn('name') !== null || undefined"
          class="mt-2 h-14 font-mono text-lg"
        />
        <FieldError :message="errorOn('name')" />
      </div>
      <div>
        <label
          for="domain-target"
          class="block font-semibold"
        >
          {{ t('addDomain.target') }}
        </label>
        <Input
          id="domain-target"
          v-model="target"
          required
          type="url"
          maxlength="2048"
          placeholder="https://www.example.com"
          :aria-invalid="errorOn('default_target') !== null || undefined"
          class="mt-2 h-14 font-mono text-lg"
        />
        <FieldError :message="errorOn('default_target')" />
      </div>
      <div v-if="owned.length > 1">
        <label
          for="domain-project"
          class="block font-semibold"
        >
          {{ t('addDomain.project') }}
        </label>
        <Select v-model="projectId">
          <SelectTrigger
            id="domain-project"
            class="mt-2 h-14 w-full bg-surface text-base"
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="item in owned"
              :key="item.id"
              :value="item.id"
              class="text-base"
            >
              {{ item.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
      <label class="flex cursor-pointer items-center gap-4">
        <Switch v-model="includeWww" />
        <span class="font-semibold">{{ t('addDomain.www') }}</span>
      </label>
      <Notice
        v-if="create.error.value && field === null"
        :message="describeError(create.error.value)"
      />
      <div>
        <Button
          type="submit"
          variant="accent"
          size="lg"
          :loading="create.isPending.value"
          :disabled="!projectId"
        >
          {{ t('addDomain.submit') }}
          <Icon name="lucide:arrow-right" />
        </Button>
      </div>
    </form>
  </div>
</template>
