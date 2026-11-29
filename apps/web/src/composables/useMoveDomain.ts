import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import type { Ref } from 'vue'

import { admin, projects } from '@/api/projects'
import { domains } from '@/api/redirects'
import type { Domain } from '@/generated'

import { domainsKey } from './useDomains'
import { projectsKey } from './useScope'

/** The members of one project, from the Members page's cache entry. */
function useMembers(projectId: Ref<string | null>, enabled: Ref<boolean>) {
  return useQuery({
    queryKey: computed(() => ['projects', projectId.value ?? '', 'members']),
    queryFn: () => projects.members(projectId.value ?? ''),
    select: (page) => page.items,
    enabled: computed(() => enabled.value && projectId.value !== null),
  })
}

/**
 * The admin's direct move of a domain to another project (decision 0004): the projects it can
 * go to, the people who lose and gain access, and the move itself, which closes the sheet.
 */
export function useMoveDomain(domain: Ref<Domain>, open: Ref<boolean>) {
  const queryClient = useQueryClient()
  const target = ref<string | null>(null)
  watch(open, (isOpen) => {
    if (!isOpen) return
    target.value = null
    move.reset()
  })

  const list = useQuery({
    queryKey: ['admin', 'projects'],
    queryFn: admin.projects,
    select: (page) => page.items,
    enabled: open,
  })
  const others = computed(() =>
    (list.data.value ?? [])
      .filter(({ id }) => id !== domain.value.project_id)
      .toSorted((a, b) => a.name.localeCompare(b.name))
  )
  const chosen = computed(() => others.value.find(({ id }) => id === target.value) ?? null)

  const fromMembers = useMembers(
    computed(() => domain.value.project_id),
    open
  )
  const toMembers = useMembers(target, open)
  const lose = computed(() => {
    const staying = new Set((toMembers.data.value ?? []).map(({ user_id }) => user_id))
    return (fromMembers.data.value ?? []).filter(({ user_id }) => !staying.has(user_id))
  })
  const gain = computed(() => {
    const had = new Set((fromMembers.data.value ?? []).map(({ user_id }) => user_id))
    return (toMembers.data.value ?? []).filter(({ user_id }) => !had.has(user_id))
  })

  const move = useMutation({
    mutationFn: (projectId: string) => domains.move(domain.value.id, projectId),
    onSuccess: (answer) => {
      queryClient.setQueryData([...domainsKey, 'one', answer.id], answer)
      void queryClient.invalidateQueries({ queryKey: domainsKey })
      void queryClient.invalidateQueries({ queryKey: projectsKey })
      void queryClient.invalidateQueries({ queryKey: ['admin', 'projects'] })
      open.value = false
    },
  })

  return {
    target,
    others,
    chosen,
    fromMembers: computed(() => fromMembers.data.value),
    toMembers: computed(() => toMembers.data.value),
    lose,
    gain,
    move,
    submit() {
      if (target.value) move.mutate(target.value)
    },
  }
}
