<script setup lang="ts">
import AccountMenu from '@/components/app/AccountMenu.vue'
import AppMark from '@/components/app/AppMark.vue'
import ProjectPicker from '@/components/app/ProjectPicker.vue'
import ProjectPickerB from '@/components/app/ProjectPickerB.vue'
import Icon from '@/components/Icon.vue'
import SearchButton from '@/components/search/SearchButton.vue'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { useScope } from '@/composables/useScope'
import { destinations } from '@/lib/navigation'
import { useReviewVariant } from '@/lib/reviewVariant'
import { useI18n } from '@/plugins/i18n'

const { t } = useI18n()
const route = useRoute()
const { canManage } = useScope()
const variant = useReviewVariant()

const shown = computed(() => destinations.filter((destination) => !('owners' in destination) || canManage.value))
/** Nested pages light up their destination: /settings/tokens is Settings. */
const isCurrent = (name: string) => route.name === name || route.meta.section === name
</script>

<template>
  <header class="flex h-header shrink-0 items-center gap-2 px-4 sm:px-8">
    <RouterLink
      :to="{ name: 'home' }"
      class="mr-2 flex shrink-0 items-center gap-3 rounded-control"
      :aria-label="t('app.name')"
    >
      <AppMark />
      <span class="font-heading text-title font-extrabold tracking-tight max-sm:hidden lg:max-xl:hidden">{{ t('app.name') }}</span>
    </RouterLink>
    <nav
      class="flex items-center gap-1 max-lg:hidden"
      :aria-label="t('nav.main')"
    >
      <RouterLink
        v-for="destination in shown"
        :key="destination.route"
        :to="{ name: destination.route }"
        class="flex h-control items-center gap-2 rounded-control px-3.5 text-lg font-semibold transition-colors motion-safe:duration-100"
        :class="
          isCurrent(destination.route) ? 'bg-fill text-primary' : 'text-muted hover:bg-card hover:text-primary'
        "
        :aria-current="isCurrent(destination.route) ? 'page' : undefined"
      >
        <Icon
          :name="destination.icon"
          size="20"
        />
        {{ t(destination.label) }}
      </RouterLink>
    </nav>
    <div class="ml-auto flex min-w-0 items-center gap-1 sm:gap-2">
      <SearchButton />
      <ProjectPickerB v-if="variant === 'b'" />
      <ProjectPicker v-else />
      <DropdownMenu>
        <DropdownMenuTrigger as-child>
          <Button
            variant="ghost"
            size="icon"
            class="lg:hidden"
            :aria-label="t('nav.menu')"
          >
            <Icon
              name="lucide:menu"
              size="22"
            />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="end"
          class="min-w-60"
        >
          <DropdownMenuItem
            v-for="destination in shown"
            :key="destination.route"
            as-child
            :class="['h-control gap-3 rounded-lg px-3 text-lg', isCurrent(destination.route) && 'bg-fill-strong']"
          >
            <RouterLink
              :to="{ name: destination.route }"
              :aria-current="isCurrent(destination.route) ? 'page' : undefined"
            >
              <Icon
                :name="destination.icon"
                size="20"
              />
              {{ t(destination.label) }}
            </RouterLink>
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <AccountMenu />
    </div>
  </header>
</template>
