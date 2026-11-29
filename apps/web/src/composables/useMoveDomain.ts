import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import type { Ref } from 'vue'

import { admin } from '@/api/projects'
import { domains } from '@/api/redirects'
import type { Domain } from '@/generated'

import { domainsKey } from './useDomains'
import { projectsKey } from './useScope'

/**
 * The admin's direct move of a domain to another project (decision 0004): the projects it can
 * go to and the move itself, which closes the sheet.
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
    move,
    submit() {
      if (target.value) move.mutate(target.value)
    },
  }
}
