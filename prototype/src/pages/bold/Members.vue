<script setup lang="ts">
import BButton from '~/components/bold/BButton.vue'
import BCopy from '~/components/bold/BCopy.vue'
import BoldFrame from '~/components/bold/BoldFrame.vue'
import Icon from '~/components/Icon.vue'
import { invites, members, roleExplain, type Role } from '~/data/mock'
import { initials } from '~/lib/utils'

/** Least to most, so the safe choice comes first. */
const roles: Role[] = ['viewer', 'editor', 'owner']
const picked = ref<Role>('editor')
const link = 'https://redirect.coderscantina.com/join/Kp7v-3Hdq'
</script>

<template>
  <BoldFrame
    active="members"
    scope="Gesundheitshaus"
    class="h-svh overflow-hidden"
  >
    <main class="mx-auto w-full max-w-[1280px] flex-1 px-4 pt-6 pb-20 sm:px-8">
      <div class="flex flex-wrap items-end justify-between gap-x-8 gap-y-4 select-none">
        <h1 class="text-[2.5rem] leading-[1.05] font-heading tracking-tight sm:text-hero">People in Gesundheitshaus</h1>
        <BButton
          tone="accent"
          size="lg"
        >
          <Icon name="lucide:user-plus" />
          Invite someone
        </BButton>
      </div>

      <div class="mt-10 overflow-hidden rounded-block bg-b-card">
        <div
          v-for="m in members"
          :key="m.email"
          class="flex flex-wrap items-center gap-x-5 gap-y-3 border-t border-b-line px-5 py-5 first:border-t-0 sm:px-7"
        >
          <span class="grid size-12 shrink-0 place-items-center rounded-full bg-b-raised text-body font-bold select-none">{{ initials(m.name) }}</span>
          <div class="min-w-0 flex-1 basis-48">
            <p class="flex items-center gap-2 text-[1.25rem] leading-tight font-semibold">
              {{ m.name }}
              <span
                v-if="m.you"
                class="text-body font-normal text-b-muted select-none"
                >(you)</span
              >
            </p>
            <p class="truncate text-body text-b-muted">{{ m.email }}</p>
          </div>
          <p class="w-36 text-body text-b-muted select-none max-md:hidden">{{ m.lastSeen === 'Now' ? 'Here now' : `Seen ${m.lastSeen.toLowerCase()}` }}</p>
          <button
            type="button"
            class="flex h-12 w-36 cursor-pointer items-center justify-between rounded-field bg-b-raised px-4 text-body font-semibold transition-colors select-none hover:bg-b-line"
          >
            {{ roleExplain[m.role].title }}
            <Icon
              name="lucide:chevron-down"
              size="18"
              class="text-b-muted"
            />
          </button>
        </div>
      </div>

      <h2 class="mt-14 text-[2rem] leading-none font-heading tracking-tight select-none">Waiting to join</h2>
      <div class="mt-5 overflow-hidden rounded-block bg-b-card">
        <div
          v-for="i in invites"
          :key="i.link"
          class="flex flex-wrap items-center gap-x-5 gap-y-2 border-t border-b-line px-5 py-5 first:border-t-0 sm:px-7"
        >
          <div class="min-w-0 flex-1 basis-60">
            <p class="truncate text-[1.25rem] leading-tight font-semibold">{{ i.email ?? 'Anyone with the link' }}</p>
            <p class="text-body text-b-muted select-none">{{ roleExplain[i.role].title }}, invited by {{ i.createdBy }}, expires {{ i.expires }}</p>
          </div>
          <BButton>
            <Icon name="lucide:copy" />
            Copy link
          </BButton>
          <BButton tone="ghost">Cancel</BButton>
        </div>
      </div>
    </main>
  </BoldFrame>

  <div
    class="fixed inset-0 bg-black/55"
    aria-hidden="true"
  />
  <aside
    role="dialog"
    aria-modal="true"
    aria-labelledby="invite-title"
    class="fixed inset-y-0 right-0 flex w-full max-w-[560px] flex-col bg-b-canvas text-b-ink dark:bg-b-card"
  >
    <div class="flex items-start justify-between gap-4 px-6 pt-7 sm:px-8">
      <h2
        id="invite-title"
        class="text-[2rem] leading-[1.1] font-heading tracking-tight select-none"
      >
        Invite someone
      </h2>
      <button
        type="button"
        class="-mt-1 -mr-2 grid size-12 shrink-0 cursor-pointer place-items-center rounded-field transition-colors hover:bg-b-raised"
        aria-label="Close"
      >
        <Icon
          name="lucide:x"
          size="22"
        />
      </button>
    </div>
    <div class="min-h-0 flex-1 overflow-y-auto px-6 pt-5 pb-8 sm:px-8">
      <p class="text-body font-semibold select-none">What can they do?</p>
      <div
        role="radiogroup"
        aria-label="Role"
        class="mt-3 flex flex-col gap-2.5"
      >
        <button
          v-for="r in roles"
          :key="r"
          type="button"
          role="radio"
          :aria-checked="picked === r"
          class="flex cursor-pointer items-start gap-4 rounded-block px-5 py-4 text-left transition-colors select-none"
          :class="picked === r ? 'bg-b-accent text-b-on-accent' : 'bg-b-card text-b-ink hover:bg-b-raised dark:bg-b-raised dark:hover:bg-b-line'"
          @click="picked = r"
        >
          <span
            class="mt-0.5 grid size-7 shrink-0 place-items-center rounded-full border-2"
            :class="picked === r ? 'border-b-on-accent bg-b-on-accent text-b-accent' : 'border-b-muted'"
          >
            <Icon
              v-if="picked === r"
              name="lucide:check"
              size="16"
            />
          </span>
          <span class="min-w-0">
            <span class="block text-title font-bold">{{ roleExplain[r].title }}</span>
            <span class="mt-1 block text-body">{{ roleExplain[r].can }}</span>
          </span>
        </button>
      </div>

      <label
        for="invite-email"
        class="mt-6 block text-body font-semibold select-none"
        >Their email <span class="font-normal text-b-muted">(optional, only they can use the link)</span></label
      >
      <input
        id="invite-email"
        placeholder="name@example.com"
        class="mt-2 h-14 w-full rounded-field border-2 border-b-line bg-b-canvas px-5 text-body text-b-ink outline-none placeholder:text-b-muted focus:border-b-accent"
      />
      <BButton
        tone="accent"
        size="lg"
        class="mt-5 w-full"
      >
        <Icon name="lucide:link" />
        Create invite link
      </BButton>

      <div class="mt-6 rounded-block bg-b-card p-5 dark:bg-b-canvas">
        <p class="text-body font-semibold select-none">Send them this link</p>
        <p class="mt-2 font-mono text-[1.0625rem] [overflow-wrap:anywhere]">{{ link }}</p>
        <div class="mt-4 flex flex-wrap items-center justify-between gap-3">
          <p class="text-body text-b-muted select-none">Works once, for 7 days.</p>
          <BCopy :value="link" />
        </div>
      </div>
    </div>
  </aside>
</template>
