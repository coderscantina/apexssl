<script setup lang="ts">
import AppShell from '~/components/app/AppShell.vue'
import PageTitle from '~/components/app/PageTitle.vue'
import RoleSelect from '~/components/blocks/RoleSelect.vue'
import CopyButton from '~/components/CopyButton.vue'
import Icon from '~/components/Icon.vue'
import { segmentedItem, segmentedTrack } from '~/components/ui/segmented'
import { invites, members, roleHint, roleLabel, type Role } from '~/data/mock'
import { initials } from '~/lib/utils'

const roles: Role[] = ['owner', 'editor', 'viewer']
const byRole = roles.map((role) => ({ role, people: members.filter((m) => m.role === role) }))
const lastSeen = (when: string) => (when === 'Now' ? 'active now' : when === 'Yesterday' ? 'active yesterday' : `active ${when}`)
</script>

<template>
  <AppShell
    active="members"
    :crumbs="['Members']"
  >
    <PageTitle
      title="Members"
      :context="`${members.length} people, ${invites.length} invited`"
    />
    <main class="grid min-h-0 flex-1 auto-rows-max content-start gap-7 overflow-y-auto px-shell-page-x py-6">
      <section
        v-for="group in byRole"
        :key="group.role"
        :aria-label="roleLabel[group.role]"
      >
        <div class="mb-3 flex items-baseline gap-2 select-none">
          <h2 class="text-[1.0625rem] font-semibold text-primary">{{ roleLabel[group.role] }}s</h2>
          <span class="text-sm text-muted">· {{ roleHint[group.role] }}</span>
        </div>
        <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
          <article
            v-for="m in group.people"
            :key="m.email"
            class="flex flex-col rounded-panel border border-hairline bg-card"
          >
            <div class="flex items-center gap-3.5 p-4">
              <span class="grid size-11 shrink-0 place-items-center rounded-full bg-fill-strong text-sm font-semibold text-primary select-none">{{ initials(m.name) }}</span>
              <div class="min-w-0 flex-1">
                <p class="truncate text-sm font-medium text-primary">
                  {{ m.name }}<span
                    v-if="m.you"
                    class="font-normal text-muted"
                  >
                    · you</span
                  >
                </p>
                <p class="truncate text-sm text-muted">{{ m.email }}</p>
              </div>
            </div>
            <div class="flex h-12 items-center gap-3 border-t border-divider pr-2 pl-4">
              <p class="min-w-0 flex-1 truncate text-xs text-muted select-none">{{ m.passkeys }} {{ m.passkeys === 1 ? 'passkey' : 'passkeys' }} · {{ lastSeen(m.lastSeen) }}</p>
              <RoleSelect
                :role="m.role"
                :disabled="m.you"
              />
            </div>
          </article>
          <article
            v-for="inv in invites.filter((i) => i.role === group.role)"
            :key="inv.link"
            class="flex flex-col rounded-panel border border-dashed border-border-strong"
          >
            <div class="flex items-center gap-3.5 p-4">
              <span class="grid size-11 shrink-0 place-items-center rounded-full border border-dashed border-border-strong text-muted">
                <Icon name="lucide:mail" />
              </span>
              <div class="min-w-0 flex-1">
                <p class="truncate text-sm font-medium text-primary">{{ inv.email ?? 'Anyone with the link' }}</p>
                <p class="truncate text-sm text-muted">Invited by {{ inv.createdBy }}</p>
              </div>
            </div>
            <div class="flex h-12 items-center gap-3 border-t border-dashed border-border-strong pr-2 pl-4">
              <p class="min-w-0 flex-1 truncate text-xs text-muted select-none">Invite expires {{ inv.expires }}</p>
              <CopyButton
                :value="inv.link"
                label="Copy invite link"
              />
              <button
                type="button"
                class="h-8 cursor-pointer rounded-md px-2.5 text-sm text-muted hover:bg-fill hover:text-primary"
              >
                Revoke
              </button>
            </div>
          </article>
        </div>
      </section>
      <section
        aria-label="New invite link"
        class="rounded-panel border border-hairline bg-card p-4.5"
      >
        <div class="flex flex-wrap items-center gap-3">
          <p class="text-sm font-medium text-primary select-none">New invite link as</p>
          <div
            :class="segmentedTrack"
            role="radiogroup"
            aria-label="Role"
          >
            <button
              v-for="r in ['editor', 'viewer', 'owner'] as const"
              :key="r"
              type="button"
              role="radio"
              :aria-checked="r === 'editor'"
              :class="segmentedItem({ size: 'md' })"
            >
              {{ roleLabel[r] }}
            </button>
          </div>
          <span class="text-sm text-muted select-none">single use, 7 days</span>
          <div class="ml-auto flex min-w-0 items-center gap-1 rounded-md bg-fill py-1 pr-1 pl-3 max-md:w-full">
            <span class="min-w-0 flex-1 truncate font-mono text-primary">https://redirect.coderscantina.com/join/Kp7v-3Hdq</span>
            <CopyButton value="https://redirect.coderscantina.com/join/Kp7v-3Hdq" />
          </div>
        </div>
      </section>
    </main>
  </AppShell>
</template>
