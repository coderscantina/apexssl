<script setup lang="ts">
import AppShell from '~/components/app/AppShell.vue'
import PageTitle from '~/components/app/PageTitle.vue'
import CreateInvite from '~/components/blocks/CreateInvite.vue'
import RoleSelect from '~/components/blocks/RoleSelect.vue'
import CopyButton from '~/components/CopyButton.vue'
import Icon from '~/components/Icon.vue'
import { Button } from '~/components/ui/button'
import { Panel } from '~/components/ui/panel'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '~/components/ui/table'
import { invites, members, roleLabel } from '~/data/mock'
import { initials } from '~/lib/utils'
</script>

<template>
  <AppShell
    active="members"
    :crumbs="['Members']"
  >
    <PageTitle
      title="Members"
      :context="`${members.length} people`"
    />
    <div class="grid min-h-0 flex-1 auto-rows-max content-start gap-6 overflow-y-auto px-shell-page-x py-6 xl:grid-cols-[minmax(0,1fr)_380px]">
      <div class="grid auto-rows-max gap-6">
        <Table label="Members">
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
                  <span class="grid size-8 shrink-0 place-items-center rounded-full bg-fill-strong text-xs font-semibold text-primary select-none">{{ initials(m.name) }}</span>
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
                class="w-36"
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

        <Panel
          title="Open invites"
          :meta="`${invites.length}`"
          flush
        >
          <ul>
            <li
              v-for="inv in invites"
              :key="inv.link"
              class="flex items-center gap-4 border-t border-divider px-4.5 py-2.5"
            >
              <div class="min-w-0 flex-1">
                <p class="truncate text-sm text-primary">
                  {{ inv.email ?? 'Anyone with the link' }}
                  <span class="text-muted">· {{ roleLabel[inv.role] }}</span>
                </p>
                <p class="truncate text-xs text-muted">By {{ inv.createdBy }}, expires {{ inv.expires }}</p>
              </div>
              <CopyButton
                :value="inv.link"
                label="Copy invite link"
              />
              <Button
                variant="ghost"
                size="sm"
                >Revoke</Button
              >
            </li>
          </ul>
        </Panel>
      </div>

      <Panel title="Invite someone">
        <CreateInvite />
      </Panel>
    </div>
  </AppShell>
</template>
