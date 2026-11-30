# Access contract

This contract owns who may do what. The server enforces it on every API call. Choices behind it are in [0002](../decisions/0002-passkeys-and-invites.md) and [0003](../decisions/0003-projects-and-roles.md).

## Principals

- **User**: signed in with a passkey, holds a session cookie. May be an instance admin, and holds at most one role per project.
- **API token**: belongs to one project and one role (editor or viewer). It acts as that role in that project only and can never reach instance settings, users or other projects.

## Roles

| Action | Viewer | Editor | Manager | Owner | Admin |
| --- | --- | --- | --- | --- | --- |
| See the project, its domains, rules, stats | yes | yes | yes | yes | yes |
| Use the URL tester, export CSV | yes | yes | yes | yes | yes |
| Create, edit, reorder, disable, delete rules, import CSV | | yes | yes | yes | yes |
| Edit a domain's default target and flags | | yes | yes | yes | yes |
| Add, transfer or remove domains | | | yes | yes | yes |
| Invite members, change roles, remove members | | | | yes | yes |
| Create and revoke project API tokens | | | | yes | yes |
| Read the project audit log | | | | yes | yes |
| Rename or delete the project | | | | yes | yes |
| Create projects | | | | | yes |
| See all projects, users and instance settings | | | | | yes |
| Issue recovery links, remove users, grant admin | | | | | yes |

- An admin acts as owner in every project without a membership.
- A project keeps at least one owner. Removing or demoting the last owner is refused.
- Owners may demote and remove other owners and themselves, as long as one owner remains.
- Tokens cannot hold the owner or manager role.
- A manager looks after domains for the project, not people: they add, transfer and remove domains but cannot see or change members, invites, tokens or the audit log.

## Choices the matrix above leaves open

Settled in milestone 01 with the API contract and tested from `fixtures/access/`:

| Call | Lowest role | Why |
| --- | --- | --- |
| List members and invites | Owner | Member identities are owner-level, like the audit log |
| "Check now" on a domain | Manager | It can make Caddy try the CA again |
| Changing `include_www` | Manager | It adds a hostname that gets a certificate |
| Other domain updates | Editor | As the matrix says |
| CSV import dry run | Editor | Same route as the write |

## Invites

- An invite link names the project and role, or "instance admin". An owner can invite to their project only, with any project role. Only admins invite admins.
- Opening the link shows who invited, the project and the role, then registers a passkey (new user) or adds the membership (signed-in user).
- A link works once and expires after 7 days by default. Owners see pending invites and can revoke them.

## Refusals

- No session or token: 401 `unauthenticated`.
- Authenticated, but the project is not visible to the principal: 404 `not_found`, so project names don't leak.
- Visible, but the role is too low: 403 `forbidden` with the required role.
- Every refusal is tested from the fixture in `fixtures/access/` (milestone 01).
