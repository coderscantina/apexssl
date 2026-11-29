import { useQuery } from '@tanstack/vue-query'

import { projects } from '@/api/projects'
import type { Project, Role } from '@/generated'

import { useSession } from './useSession'

export const projectsKey = ['projects'] as const

/** Per browser, like the theme: the last project picked. */
const STORAGE_KEY = 'apexssl:project'

function stored(): string | null {
  try {
    return localStorage.getItem(STORAGE_KEY)
  } catch {
    return null
  }
}

const chosenId = ref<string | null>(stored())

/**
 * The project the top bar picked. Admins can pick "All projects" (`project` null); everyone else
 * always has one of theirs, the first by default. `role` is the caller's role there, and owner
 * for an admin anywhere.
 */
export function useScope() {
  const { user, isAdmin } = useSession()
  const query = useQuery({
    queryKey: projectsKey,
    queryFn: projects.list,
    enabled: computed(() => user.value !== null),
    select: (page) => page.items,
  })
  const list = computed<Project[]>(() => query.data.value ?? [])

  const project = computed<Project | null>(
    () => list.value.find(({ id }) => id === chosenId.value) ?? (isAdmin.value ? null : (list.value[0] ?? null))
  )
  const role = computed<Role | null>(() => project.value?.role ?? (isAdmin.value ? 'owner' : null))

  return {
    projects: list,
    isLoading: query.isLoading,
    project,
    role,
    /** Owner of the picked project, or an admin with "All projects". */
    canManage: computed(() => role.value === 'owner'),
    choose(id: string | null) {
      chosenId.value = id
      try {
        if (id) localStorage.setItem(STORAGE_KEY, id)
        else localStorage.removeItem(STORAGE_KEY)
      } catch {
        // The choice still holds for this page load.
      }
    },
  }
}
