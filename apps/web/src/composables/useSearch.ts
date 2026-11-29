import { useQueries, useQuery } from '@tanstack/vue-query'
import { refDebounced } from '@vueuse/core'
import type { Ref } from 'vue'
import type { RouteLocationRaw } from 'vue-router'

import { admin, projects as projectsApi } from '@/api/projects'
import { rules } from '@/api/redirects'
import { accountPages, settingsPages, type SubPage } from '@/lib/navigation'
import { prefixBase } from '@/lib/rules'
import { rankOf, type SearchKind } from '@/lib/search'
import { useI18n } from '@/plugins/i18n'

import { useDomainList } from './useDomains'
import { useScope } from './useScope'
import { useSession } from './useSession'

export interface SearchHit {
  /** Unique across kinds, the listbox value. */
  key: string
  kind: SearchKind
  title: string
  detail?: string
  /** Paths show in monospace. */
  mono?: boolean
  to: RouteLocationRaw
  /** Picks this project before going, for hits that live in one. */
  projectId?: string
  /** See `rankOf`. */
  rank: number
}

export const kindIcons: Record<SearchKind, string> = {
  domain: 'lucide:globe',
  rule: 'lucide:signpost',
  project: 'lucide:folder',
  member: 'lucide:user-round',
  page: 'lucide:settings',
}

/** Rules are searched on the server, a few per domain, once the query has this many characters. */
const RULE_QUERY_MIN = 2
const RULES_PER_DOMAIN = 3

/**
 * Cmd+K: jump to a domain, rule, project, person or settings page. Domains, projects, people and
 * pages are matched in the browser; rules are asked of each domain in the picked scope. Loads
 * only while `active`.
 */
export function useSearch(query: Ref<string>, active: Ref<boolean>) {
  const { t } = useI18n()
  const { isAdmin } = useSession()
  const { projects, project, canManage } = useScope()
  const { domains } = useDomainList({ every: true })
  const needle = computed(() => query.value.trim().toLowerCase())
  const ruleNeedle = refDebounced(needle, 200)

  // The same cache entries as the Users and Members pages, so they hold the same shape.
  const users = useQuery({
    queryKey: ['admin', 'users'],
    queryFn: admin.users,
    select: (page) => page.items,
    enabled: computed(() => active.value && isAdmin.value),
  })
  const members = useQuery({
    queryKey: computed(() => ['projects', project.value?.id ?? '', 'members']),
    queryFn: () => projectsApi.members(project.value?.id ?? ''),
    select: (page) => page.items.map((member) => ({ ...member, id: member.user_id })),
    enabled: computed(() => active.value && !isAdmin.value && project.value !== null && canManage.value),
  })
  const people = computed(() => (isAdmin.value ? users.data.value : members.data.value) ?? [])

  const scoped = computed(() => domains.value.filter((domain) => !project.value || domain.project_id === project.value.id))
  const ruleQueries = useQueries({
    queries: computed(() =>
      scoped.value.map((domain) => ({
        queryKey: ['rules', domain.id, 'search', ruleNeedle.value],
        queryFn: () => rules.top(domain.id, { q: ruleNeedle.value, sort: 'hits' }, RULES_PER_DOMAIN),
        enabled: active.value && ruleNeedle.value.length >= RULE_QUERY_MIN,
        staleTime: 30_000,
        select: (page: Awaited<ReturnType<typeof rules.top>>) => page.items.map((rule) => ({ rule, domain })),
      }))
    ),
  })

  const pages = computed(() => {
    const visible = (page: SubPage) => !page.admin || isAdmin.value
    return [
      { route: 'add-domain', label: t('search.pages.addDomain') },
      ...[...settingsPages, ...accountPages].filter(visible).map((page) => ({ route: page.route, label: t(page.label) })),
    ]
  })

  const hits = computed<SearchHit[]>(() => {
    const found: SearchHit[] = []
    const add = (hit: Omit<SearchHit, 'rank'>, rank: number | null) => rank !== null && found.push({ ...hit, rank })
    const q = needle.value

    for (const domain of domains.value) {
      add(
        {
          key: `domain:${domain.id}`,
          kind: 'domain',
          title: domain.name,
          detail: domain.project_name,
          to: { name: 'domain', params: { id: domain.id } },
        },
        rankOf(q, domain.name, domain.project_name)
      )
    }
    if (ruleNeedle.value.length >= RULE_QUERY_MIN && ruleNeedle.value === q) {
      for (const { rule, domain } of ruleQueries.value.flatMap((result) => result.data ?? [])) {
        const source = rule.kind === 'prefix' ? prefixBase(rule.source) : rule.source
        add(
          {
            key: `rule:${rule.id}`,
            kind: 'rule',
            title: source,
            detail: t('search.ruleOn', { domain: domain.name }),
            mono: true,
            to: { name: 'rules-domain', params: { domainId: domain.id }, query: { q: source } },
          },
          rankOf(q, source, rule.target) ?? 3
        )
      }
    }
    for (const item of projects.value) {
      add(
        { key: `project:${item.id}`, kind: 'project', title: item.name, to: { name: 'home' }, projectId: item.id },
        rankOf(q, item.name)
      )
    }
    for (const person of people.value) {
      add(
        {
          key: `member:${person.id}`,
          kind: 'member',
          title: person.name,
          detail: person.email,
          to: isAdmin.value ? { name: 'settings-users' } : { name: 'members' },
        },
        rankOf(q, person.name, person.email)
      )
    }
    for (const page of pages.value) {
      add({ key: `page:${page.route}`, kind: 'page', title: page.label, to: { name: page.route } }, rankOf(q, page.label))
    }
    return found
  })

  return { hits, searching: computed(() => ruleQueries.value.some((result) => result.isFetching)) }
}

/** Opens a hit: picks its project first when it has one. */
export function useSearchGo() {
  const router = useRouter()
  const { choose } = useScope()
  return (hit: SearchHit) => {
    if (hit.projectId) choose(hit.projectId)
    return router.push(hit.to)
  }
}
