<script setup lang="ts">
import { useMutation, useQueryClient } from '@tanstack/vue-query'

import { domains } from '@/api/redirects'
import FieldError from '@/components/app/FieldError.vue'
import Sentence from '@/components/app/Sentence.vue'
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { domainsKey } from '@/composables/useDomains'
import type { Domain } from '@/generated'
import { describeError } from '@/lib/errors'
import { shortUrl } from '@/lib/rules'
import { withCode } from '@/lib/sentence'
import { useI18n } from '@/plugins/i18n'

/** "Links without a rule go to …" with an inline "Change" for editors. */
const props = defineProps<{ domain: Domain; canEdit: boolean }>()

const { t } = useI18n()
const queryClient = useQueryClient()
const editing = ref(false)
const target = ref('')
const field = useTemplateRef<InstanceType<typeof Input>>('field')

async function start() {
  target.value = props.domain.default_target
  save.reset()
  editing.value = true
  await nextTick()
  field.value?.select()
}

const save = useMutation({
  mutationFn: () => domains.update(props.domain.id, { default_target: target.value.trim() }),
  onSuccess: (answer) => {
    queryClient.setQueryData([...domainsKey, 'one', props.domain.id], answer)
    void queryClient.invalidateQueries({ queryKey: [...domainsKey, 'list'] })
    editing.value = false
  },
})
</script>

<template>
  <form
    v-if="editing"
    class="flex flex-wrap items-start gap-2"
    @submit.prevent="save.mutate()"
    @keydown.esc="editing = false"
  >
    <div class="min-w-0 flex-1 basis-80">
      <Input
        ref="field"
        v-model="target"
        type="url"
        required
        maxlength="2048"
        :aria-label="t('domainSettings.target')"
        :aria-invalid="save.error.value ? true : undefined"
        class="font-mono text-base"
      />
      <FieldError :message="save.error.value ? describeError(save.error.value) : null" />
    </div>
    <Button
      type="submit"
      variant="accent"
      :loading="save.isPending.value"
    >
      {{ t('actions.save') }}
    </Button>
    <Button
      type="button"
      variant="ghost"
      @click="editing = false"
    >
      {{ t('actions.cancel') }}
    </Button>
  </form>
  <div
    v-else
    class="flex flex-wrap items-center gap-x-4 gap-y-1"
  >
    <Sentence
      class="text-muted"
      :segments="withCode('rules.defaultSentence', { target: shortUrl(domain.default_target) })"
    />
    <button
      v-if="canEdit"
      type="button"
      class="inline-flex cursor-pointer items-center gap-1.5 rounded-md font-semibold hover:underline"
      @click="start"
    >
      <Icon name="lucide:pencil" />
      {{ t('actions.change') }}
    </button>
  </div>
</template>
