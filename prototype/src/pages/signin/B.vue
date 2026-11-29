<script setup lang="ts">
import Brand from '~/components/app/Brand.vue'
import GuestLayout from '~/components/app/GuestLayout.vue'
import InviteForm from '~/components/blocks/InviteForm.vue'
import Icon from '~/components/Icon.vue'
import { instance } from '~/data/mock'
</script>

<template>
  <GuestLayout>
    <div class="grid min-h-svh lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
      <section class="flex flex-col px-10 py-8 max-lg:px-5 max-lg:py-6">
        <Brand class="self-start" />
        <div class="my-auto max-w-[520px] py-12 max-lg:py-8">
          <h2 class="text-[2rem] leading-10 font-semibold tracking-tight text-primary select-none">Redirects for naked domains, with certificates on demand.</h2>
          <p class="mt-3 text-[1.0625rem] leading-7 text-foreground select-none">Point a domain here, set the rules, and ApexSSL answers every request with the right Location. Test any URL before you ship it.</p>
          <div class="mt-10 rounded-panel border border-hairline bg-card p-1.5 max-lg:hidden">
            <div class="flex items-center gap-2.5 rounded-[10px] bg-fill px-3.5 py-3">
              <Icon
                name="lucide:lock"
                class="shrink-0 text-status-up"
              />
              <span class="min-w-0 truncate font-mono text-primary">https://schlafteq.ch/schlafexperte/wien</span>
            </div>
            <div class="flex items-center gap-3 px-3.5 py-2.5 text-sm text-muted select-none">
              <Icon
                name="lucide:corner-down-right"
                class="shrink-0"
              />
              <span class="font-semibold text-primary tabular-nums">301</span>
              <span>exact rule, 1 of 675</span>
            </div>
            <div class="flex items-center gap-2.5 rounded-[10px] bg-fill px-3.5 py-3">
              <Icon
                name="lucide:arrow-right"
                class="shrink-0 text-accent-text"
              />
              <span class="min-w-0 truncate font-mono text-primary">https://schlafteq.com/de-ch/standorte/wien</span>
            </div>
          </div>
        </div>
        <p class="text-sm text-muted select-none max-lg:hidden">Open source under MIT · v{{ instance.version }} on {{ instance.host }}</p>
      </section>
      <section class="flex items-center justify-center bg-surface px-6 py-12 lg:m-shell-inset lg:rounded-canvas">
        <div class="w-full max-w-[400px]">
          <InviteForm />
          <p class="mt-6 text-center text-sm text-muted select-none">This invite expires in 6 days.</p>
        </div>
      </section>
    </div>
  </GuestLayout>
</template>
