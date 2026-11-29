<script setup lang="ts">
import AppShell from '~/components/app/AppShell.vue'
import RulesEditor from '~/components/rules/RulesEditor.vue'
</script>

<template>
  <AppShell :crumbs="['Domains', 'schlafteq.ch', 'Rules']">
    <RulesEditor />
  </AppShell>
</template>
