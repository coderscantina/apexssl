<script setup lang="ts">
import RoleSelect from '~/components/blocks/RoleSelect.vue'
import CopyButton from '~/components/CopyButton.vue'
import Mark from '~/components/frame/Mark.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '~/components/ui/table'
import { invites, members, roleLabel } from '~/data/mock'
import { initials } from '~/lib/utils'

/** The members page of the round 2 shell: people, then open invites. "Invite" opens the overlay. */
</script>

<template>
  <main class="min-h-0 flex-1 overflow-y-auto">
    <div class="mx-auto flex max-w-[1100px] flex-col gap-6 px-shell-page-x py-8">
      <div class="flex flex-wrap items-end gap-3 select-none">
        <div class="min-w-0">
          <h1 class="text-2xl font-semibold tracking-tight text-primary">Members</h1>
          <p class="mt-1 text-sm text-muted">{{ members.length }} people and {{ invites.length }} open invites in Gesundheitshaus</p>
        </div>
        <Button
          variant="accent"
          class="ml-auto h-9 px-3.5 shadow-none"
        >
          <Icon name="lucide:user-plus" />
          Invite
        </Button>
      </div>

      <Table
        label="Members"
        class="[&_td:not(:first-child)]:border-l-0"
      >
        <TableHeader>
          <TableRow>
            <TableHead>Name</TableHead>
            <TableHead>Role</TableHead>
            <TableHead numeric>Passkeys</TableHead>
            <TableHead>Last active</TableHead>
            <TableHead class="w-12"><span class="sr-only">Actions</span></TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow
            v-for="m in members"
            :key="m.email"
          >
            <TableCell
              kind="subject"
              class="h-table-row-stacked"
            >
              <div class="flex min-w-0 items-center gap-3">
                <Mark
                  :label="initials(m.name)"
                  round
                  :size="32"
                />
                <div class="min-w-0">
                  <p class="truncate">
                    {{ m.name }}<span
                      v-if="m.you"
                      class="font-normal text-muted"
                    >
                      · you</span
                    >
                  </p>
                  <p class="truncate text-xs font-normal text-muted">{{ m.email }}</p>
                </div>
              </div>
            </TableCell>
            <TableCell class="w-40 py-0">
              <RoleSelect
                :role="m.role"
                :disabled="m.you"
              />
            </TableCell>
            <TableCell
              kind="numeric"
              class="w-28"
              >{{ m.passkeys }}</TableCell
            >
            <TableCell
              kind="secondary"
              class="w-36 whitespace-nowrap"
              >{{ m.lastSeen }}</TableCell
            >
            <TableCell class="w-12 px-2">
              <Button
                v-if="!m.you"
                variant="ghost"
                size="icon"
                :aria-label="`Actions for ${m.name}`"
                class="text-muted"
              >
                <Icon name="lucide:ellipsis" />
              </Button>
            </TableCell>
          </TableRow>
        </TableBody>
      </Table>

      <section class="flex flex-col gap-3">
        <h2 class="text-sm font-semibold text-primary select-none">Open invites</h2>
        <Table
          label="Open invites"
          class="[&_td:not(:first-child)]:border-l-0"
        >
          <TableBody>
            <TableRow
              v-for="inv in invites"
              :key="inv.link"
            >
              <TableCell kind="subject">
                <span class="block truncate">{{ inv.email ?? 'Anyone with the link' }}</span>
              </TableCell>
              <TableCell class="w-40">{{ roleLabel[inv.role] }}</TableCell>
              <TableCell
                kind="secondary"
                class="whitespace-nowrap"
                >By {{ inv.createdBy }}, expires {{ inv.expires }}</TableCell
              >
              <TableCell class="w-36 px-2">
                <span class="flex items-center justify-end gap-1">
                  <CopyButton
                    :value="inv.link"
                    label="Copy invite link"
                  />
                  <Button
                    variant="ghost"
                    size="sm"
                    >Revoke</Button
                  >
                </span>
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </section>
    </div>
  </main>
</template>
