# Milestone 03: Identity, projects and access

## Outcome

A first admin created with `apexssl invite --admin` signs in with a passkey, creates projects, invites owners, editors and viewers by link, and issues API tokens. Every API call is authorized against the access contract, and every write lands in the project audit log.

## Dependencies and ownership

Requires 01. The identity role owns `apps/server/src/{identity,access,projects,tokens,audit}` and their protocol types and migrations (integrated by the engine role).

## Work

1. Passkey registration and sign-in with `webauthn-rs` per [0002](../decisions/0002-passkeys-and-invites.md): challenge storage, discoverable credentials, several passkeys per user, rename and remove, last passkey kept.
2. Sessions copied from holocron: opaque token cookie, Origin check and request marker header for browser writes, sign-out, session list with revoke.
3. Invite and recovery links: `apexssl invite --admin`, `apexssl recover <user>`, owner invites to a project role, admin invites to admin, expiry, single use, revoke.
4. Projects, memberships and roles. The `access` module resolves a principal (session or token) and checks a required role per the [access contract](../contracts/access.md). Replace 02's stub.
5. Project API tokens: create (secret shown once), list, revoke, last used time.
6. Audit log per [0006](../decisions/0006-stats-and-audit.md): one entry per write, bulk writes summarized, cursor-paginated read.

## Acceptance criteria

- Every row of `fixtures/access/` passes as an API test, for sessions and tokens.
- Sign-in, invite acceptance and recovery pass in Playwright with a virtual authenticator.
- An invite or recovery link fails on second use and after expiry, tested.
- The last owner of a project cannot be removed or demoted, tested.
- Every write route produces an audit entry, checked by a test that walks the route table.

## Evidence and handoff

Report in `docs/evidence/m03-identity-projects-and-access.md`. Hands the session, member, token and audit API to 04.
