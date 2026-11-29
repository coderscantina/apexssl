<script setup lang="ts">
import Icon from '@/components/Icon.vue'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { useI18n } from '@/plugins/i18n'

/** "Add a domain" with the field built in. Adding goes on to the first onboarding step. */
const { t } = useI18n()
const router = useRouter()
const name = ref('')

function add() {
  void router.push({ name: 'add-domain', query: name.value.trim() ? { name: name.value.trim() } : {} })
}
</script>

<template>
  <section class="flex flex-col rounded-panel border border-hairline bg-card p-7">
    <p class="flex items-center gap-2 font-semibold text-muted select-none">
      <Icon
        name="lucide:plus"
        size="18"
      />
      {{ t('home.addLabel') }}
    </p>
    <h2 class="mt-3 text-[1.75rem] leading-tight">{{ t('home.addTitle') }}</h2>
    <p class="mt-3 text-muted">{{ t('home.addBody') }}</p>
    <form
      class="mt-auto flex gap-2 pt-8"
      @submit.prevent="add"
    >
      <Input
        v-model="name"
        :aria-label="t('addDomain.name')"
        placeholder="example.com"
        autocapitalize="off"
        spellcheck="false"
        class="h-control text-base"
      />
      <Button
        type="submit"
        variant="accent"
      >
        {{ t('home.add') }}
      </Button>
    </form>
  </section>
</template>
