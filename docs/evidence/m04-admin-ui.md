# Milestone 04 evidence: admin UI

Integration branch `integration/first-release`, 2026-11-29. Bun, Vite, Vue 3, Chromium through Playwright, macOS arm64.

## Delivered

- `apps/web`: Vite, Tailwind 4 tokens, UI primitives from holocron, Bricolage Grotesque, vue-router, Vue Query on the generated types, one `en.json`.
- Sign-in, invite accept and recovery with passkeys. Shell with the project picker, Cmd+K search, account menu and the Appearance page.
- Home, Domains, add-domain onboarding with live DNS checks, domain settings with remove and the admin's move, the rules editor (sentences and the grid, URL tester, CSV import with a diff, export), Stats, Members and invites, API tokens, project activity, instance activity, users and projects.
- Round 4 settled the screens the first review did not cover (scores 9 of 10, no notes): Stats B, instance activity A, project picker B, search B, move A. The losing variants and the `?v=b` switch are gone, and the rules are in [design.md](../design.md).
- `prototype/` deleted.

## Checks

| Check | Result |
| --- | --- |
| `bun run typecheck`, `bun run lint`, `bun run test` | Pass, 44 tests in 10 files |
| `bun run build` | Pass, through `scripts/e2e.sh` |
| `scripts/e2e.sh` | 2 journeys pass (identity 27 s, redirects 39 s), each screen checked for horizontal overflow in dark and light at 1440, 1024, 768 and 390 px |

## Acceptance criteria

| Criterion | Status |
| --- | --- |
| Every screen matches its settled rule; uncovered screens reached 8 or higher | Met: round 4 winners scored 9, every crop looked at |
| Journey: admin invite, project creation, owner invite, onboarding to active, rule edit, URL tester, CSV import, viewer cannot edit | Met except two items. The journeys invite an editor and a viewer, not an owner (the same role sheet and accept page, the owner's rights are in the access matrix). Onboarding stops at "Waiting for 2 of 2 records" because DNS cannot pass on the test machine; reaching `issuing` with Caddy's internal CA is covered by `apps/server/tests/caddy.rs`, not in the browser |
| Every screen in light and dark at 1440, 1024, 768 and 390 px without clipping or horizontal overflow | Met: 29 screens, 232 shots, no page overflow. The rules grid scrolls sideways inside its card at 768 and 390 px, by design for a spreadsheet |
| `bun run typecheck`, `bun run lint`, `bun run test` pass | Met |

## Screenshots

[m04/](m04/) holds each screen dark at 1440 and light at 390 px. The full set at all four widths comes from `APEXSSL_E2E_SHOTS=<dir> scripts/e2e.sh`.

## Not verified

- A domain reaching "Working" in the browser, and a real Let's Encrypt certificate (milestone 05 on a throwaway VM).
- Safari and Firefox. The journeys run in Chromium only.
- Stats with real traffic: the journey's domain has no visits, so the screenshots show the empty states. Round 4 rated the filled page on the ops02 data.
