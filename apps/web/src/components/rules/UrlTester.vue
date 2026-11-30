<script setup lang="ts">
import { watchDebounced } from '@vueuse/core'

import { domains } from '@/api/redirects'
import Sentence from '@/components/app/Sentence.vue'
import Icon from '@/components/Icon.vue'
import type { Rule, TestResult } from '@/generated'
import { describeError } from '@/lib/errors'
import { shortUrl, testReason } from '@/lib/rules'
import { withCode } from '@/lib/sentence'
import { useI18n } from '@/plugins/i18n'

/**
 * "Try a link": asks the live snapshot where a link goes, as you type, and says why. `result`
 * is the answer, for the page to offer the rule behind it.
 */
const props = defineProps<{ domainId: string; domainName: string; rules: Rule[] }>()
const result = defineModel<TestResult | null>('result', { required: true })

const { t } = useI18n()
const link = ref('')
const problem = ref<string | null>(null)

/** A path stays a path, a URL stays a URL, and "example.com/x" gets its https://. */
const asUrl = (input: string) => (input.startsWith('/') || /^https?:\/\//i.test(input) ? input : `https://${input}`)

let pending: AbortController | null = null
async function ask() {
  pending?.abort()
  const input = link.value.trim()
  if (!input) {
    result.value = null
    problem.value = null
    return
  }
  pending = new AbortController()
  try {
    result.value = await domains.test(props.domainId, asUrl(input), pending.signal)
    problem.value = null
  } catch (error) {
    if (error instanceof DOMException && error.name === 'AbortError') return
    result.value = null
    problem.value = describeError(error)
  }
}
watchDebounced(link, ask, { debounce: 250 })
/** A rule edit can change the answer: ask again. */
watch(() => props.rules, ask)
/** Another domain starts empty. */
watch(
  () => props.domainId,
  () => {
    link.value = ''
    result.value = null
    problem.value = null
  }
)

const rule = computed(() => props.rules.find(({ id }) => id === result.value?.rule_id))
</script>

<template>
  <section
    class="rounded-panel bg-accent p-5 text-accent-foreground sm:p-8"
    data-testid="url-tester"
  >
    <label
      for="try-link"
      class="font-heading text-title font-extrabold"
    >
      {{ t('rules.tester.title') }}
    </label>
    <input
      id="try-link"
      v-model="link"
      type="text"
      inputmode="url"
      autocapitalize="off"
      autocomplete="off"
      spellcheck="false"
      :placeholder="`${domainName}/`"
      class="mt-4 h-16 w-full rounded-control bg-accent-foreground px-6 font-mono text-lg text-accent caret-accent placeholder:text-accent/60 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-foreground"
    />
    <div
      class="mt-5 min-h-16"
      aria-live="polite"
    >
      <template v-if="result">
        <p class="flex items-start gap-3 text-xl font-bold sm:text-2xl">
          <Icon
            name="lucide:arrow-right"
            size="26"
            class="mt-0.5 shrink-0"
          />
          <Sentence
            tag="span"
            inherit
            class="min-w-0"
            :segments="withCode('rules.tester.goesTo', { location: shortUrl(result.location) })"
            data-testid="tester-location"
          />
        </p>
        <Sentence
          inherit
          class="mt-2 sm:pl-[2.375rem]"
          :segments="testReason(result, rule, link)"
          data-testid="tester-reason"
        />
      </template>
      <p
        v-else-if="problem"
        class="flex items-start gap-3 font-semibold"
      >
        <Icon
          name="lucide:circle-alert"
          size="20"
          class="mt-0.5 shrink-0"
        />
        {{ problem }}
      </p>
      <p
        v-else
        class="text-lg opacity-72"
      >
        {{ t('rules.tester.hint') }}
      </p>
    </div>
  </section>
</template>
