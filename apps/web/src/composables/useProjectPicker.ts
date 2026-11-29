import type { DomainSummary } from '@/generated'

import { useDomainList } from './useDomains'
import { useScope } from './useScope'
import { useSession } from './useSession'

/** The value of "All projects" in the picker's list. */
export const ALL_PROJECTS = 'all'

/** The project picker's state: open, the filter text, the projects it matches, and picking one. */
export function useProjectPicker() {
  const { isAdmin } = useSession()
  const { projects, project, choose } = useScope()
  const open = ref(false)
  const query = ref('')
  watch(open, (isOpen) => isOpen || (query.value = ''))

  /** Every domain the caller sees, whatever is picked, grouped by project. */
  const { domains } = useDomainList({ every: true })
  const byProject = computed(() => {
    const groups = new Map<string, DomainSummary[]>()
    for (const domain of domains.value) groups.set(domain.project_id, [...(groups.get(domain.project_id) ?? []), domain])
    return groups
  })

  const needle = computed(() => query.value.trim().toLowerCase())
  return {
    domainTotal: computed(() => domains.value.length),
    domainsOf: (projectId: string): DomainSummary[] => byProject.value.get(projectId) ?? [],
    open,
    query,
    isAdmin,
    project,
    picked: computed(() => project.value?.id ?? ALL_PROJECTS),
    /** Five projects and up get a filter field. */
    searchable: computed(() => projects.value.length >= 5),
    showAll: computed(() => isAdmin.value && !needle.value),
    shown: computed(() => projects.value.filter(({ name }) => name.toLowerCase().includes(needle.value))),
    pick(value: unknown) {
      if (typeof value !== 'string') return
      choose(value === ALL_PROJECTS ? null : value)
      open.value = false
    },
  }
}
