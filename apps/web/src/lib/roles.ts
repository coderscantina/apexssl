import type { Role } from '@/generated'

/** Each project role can do everything the roles ranked below it can. */
const rank: Record<Role, number> = { viewer: 0, editor: 1, manager: 2, owner: 3 }

/** The project roles from least to most. */
export const roles = (Object.keys(rank) as Role[]).sort((a, b) => rank[a] - rank[b])

/** Whether `role` can do what `need` can. No role can do nothing. */
export const atLeast = (role: Role | null | undefined, need: Role) => role != null && rank[role] >= rank[need]
