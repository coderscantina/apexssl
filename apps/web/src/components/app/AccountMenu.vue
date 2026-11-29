<script setup lang="ts">
import Icon from '@/components/Icon.vue'
import { Avatar } from '@/components/ui/avatar'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { useSession } from '@/composables/useSession'
import { useI18n } from '@/plugins/i18n'

/** The avatar: who is signed in, the account pages, and sign-out. Flat, no submenus. */
const { t } = useI18n()
const { user, signOut } = useSession()

const links = [
  { route: 'account', label: 'nav.passkeys', icon: 'lucide:key-round' },
  { route: 'appearance', label: 'nav.appearance', icon: 'lucide:palette' },
] as const
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger
      class="shrink-0 cursor-pointer rounded-full"
      :aria-label="t('nav.account')"
      data-testid="account-menu"
    >
      <Avatar :name="user?.name" />
    </DropdownMenuTrigger>
    <DropdownMenuContent
      align="end"
      class="w-72"
    >
      <div class="px-3 pt-2 pb-3">
        <p class="truncate font-semibold">{{ user?.name }}</p>
        <p class="truncate text-sm text-muted">{{ user?.email }}</p>
      </div>
      <DropdownMenuSeparator />
      <DropdownMenuItem
        v-for="link in links"
        :key="link.route"
        as-child
        class="h-control-sm gap-3 px-3 text-base"
      >
        <RouterLink :to="{ name: link.route }">
          <Icon
            :name="link.icon"
            size="18"
          />
          {{ t(link.label) }}
        </RouterLink>
      </DropdownMenuItem>
      <DropdownMenuSeparator />
      <DropdownMenuItem
        class="h-control-sm gap-3 px-3 text-base"
        @select="signOut.mutate()"
      >
        <Icon
          name="lucide:log-out"
          size="18"
        />
        {{ t('nav.signOut') }}
      </DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
