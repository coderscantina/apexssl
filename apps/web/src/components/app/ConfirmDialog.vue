<script setup lang="ts">
import Notice from '@/components/app/Notice.vue'
import { Button } from '@/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog'
import { useI18n } from '@/plugins/i18n'

/** Asks once before something that can't be taken back. Stays open with the error if it fails. */
defineProps<{
  title: string
  body: string
  confirm: string
  loading?: boolean
  error?: string | null
}>()
const emit = defineEmits<{ confirm: [] }>()
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent>
      <DialogTitle class="pr-8">{{ title }}</DialogTitle>
      <DialogDescription class="text-muted">{{ body }}</DialogDescription>
      <Notice
        v-if="error"
        :message="error"
      />
      <DialogFooter class="mt-2 gap-2">
        <Button
          variant="ghost"
          @click="open = false"
        >
          {{ t('actions.cancel') }}
        </Button>
        <Button
          variant="problem"
          :loading="loading"
          @click="emit('confirm')"
        >
          {{ confirm }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
