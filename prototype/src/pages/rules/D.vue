<script setup lang="ts">
import ScopeShell from '~/components/frame/ScopeShell.vue'
import RulesEditor from '~/components/rules/RulesEditor.vue'
</script>

<template>
  <ScopeShell
    tab="Rules"
    project="gesundheitshaus"
    domain="schlafteq.ch"
    :status="false"
  >
    <h1 class="sr-only">Rules for schlafteq.ch</h1>
    <RulesEditor />
  </ScopeShell>
</template>
