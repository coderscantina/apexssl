<script setup lang="ts">
import { useI18n } from '@/plugins/i18n'

const { t } = useI18n()
</script>

<template>
  <h1 class="page-title">{{ t('nav.domains') }}</h1>
</template>
