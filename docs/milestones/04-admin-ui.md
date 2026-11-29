# Milestone 04: Admin UI

## Outcome

An owner onboards a domain from "add" to "active" without reading docs, an editor maintains a 700-entry path map and checks it with the URL tester, a viewer reads hit stats and unmatched paths, and an admin manages users and projects. Every screen follows [design.md](../design.md) in light and dark, at desktop and phone widths.

## Dependencies and ownership

Requires 01 for generated types. Screens wire to the APIs of 02 and 03 as they land. The frontend role owns `apps/web`. Tokens, the component library and the locale catalog are frontend-owned shared files.

## Work

1. The design review is done: build to the settled rules in [design.md](../design.md), using the `/v/<surface>/f` routes in `prototype/` as the reference (run it with `bun run dev` in `prototype/`). Screens the review did not cover (Domains list, Stats, Settings, Tokens, Audit, the admin's users and projects, the scope picker and Cmd+K) follow the same rules and go through one `design-variants` round of their own. `prototype/` is deleted when this milestone closes.
2. Scaffold `apps/web` like holocron and v1per: Vite, Tailwind 4 tokens, UI primitives copied from holocron (MIT, see [design.md](../design.md)), Bricolage Grotesque via @fontsource, vue-router, Vue Query on generated types, vue-i18n with one `en.json`.
3. Sign-in, invite acceptance and recovery screens with WebAuthn.
4. Shell: project switcher, navigation, account menu, Appearance page (theme, accent).
5. Domains: list with state per the [domain lifecycle contract](../contracts/domain-lifecycle.md), add-domain onboarding with records and copy buttons and live recheck, transfer flow, domain settings, remove.
6. Rules editor: one view for exact, prefix and regex rules with search, inline edit, reorder for regex, bulk CSV import with a diff preview, export, and the URL tester.
7. Stats: hits per domain and rule over time, top unmatched paths with "add rule" from a path.
8. Members, invites, API tokens, audit log, and the admin's users and projects pages.

## Acceptance criteria

- Every screen matches its settled rule in design.md, and the screens the review did not cover reached 8 or higher in their own round.
- A Playwright journey covers: admin invite, project creation, owner invite, domain onboarding to active (against 02 with Caddy's internal CA), rule edit, URL tester, CSV import, viewer cannot edit.
- Every screen is captured in light and dark at 1440, 1024, 768 and 390 px without clipping or horizontal overflow.
- `bun run typecheck`, `bun run lint`, `bun run test` pass.

## Evidence and handoff

Report in `docs/evidence/m04-admin-ui.md`, screenshots in `docs/evidence/m04/`. Hands the built UI to 05.
