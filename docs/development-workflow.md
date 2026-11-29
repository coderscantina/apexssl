# Development workflow

Use this document when taking work, changing shared interfaces, or closing a milestone. Product scope lives in [the technical briefing](technical-briefing.md). Acceptance criteria live in [the milestone files](milestones/README.md).

## Begin an assignment

Read the assigned milestone, its dependencies, the contracts and decisions it links, and the code it touches. State the files the task owns, the interface it consumes, the behavior it adds, and the check that proves it. Ask the integration role to settle overlapping ownership before two agents change the same migration or protocol type.

One task produces one usable behavior, such as a prefix rule answering with its remainder, a domain moving from `pending_dns` to `issuing`, or an invite link working once. Keep tasks small enough to review in one pass. Briefs are written for an agent that knows nothing of earlier conversations.

## Roles and module ownership

Roles are responsibilities, not people.

- **Integration**: contracts, fixtures, source pins, release, deploy, the ops02 cutover.
- **Engine**: workspace scaffold, redirect engine and listener, domain lifecycle, stats, importers, migrations.
- **Identity**: passkeys, sessions, invites, projects, access checks, tokens, audit.
- **Frontend**: `apps/web`, tokens, components, locale catalog, design review.

| Module | Owned paths | Owner | Interface and test surface |
| --- | --- | --- | --- |
| Protocol | `crates/protocol`, `apps/web/src/generated` (generated) | Integration | Request and response types, error codes, OpenAPI, drift check |
| Engine | `crates/engine` | Engine | `Snapshot::resolve(host, path, query) -> Outcome`, tested against `fixtures/rules` and `fixtures/ops02` |
| Server startup | `apps/server/src/{main,config,db,state}.rs`, `migrations/` | Engine | Config, lifecycle, migrations |
| Redirects and domains | `apps/server/src/{redirect,domains,dns}` | Engine | Redirect listener, ask endpoint, lifecycle worker |
| Stats | `apps/server/src/stats` | Engine | Counter flush, prune, stats queries |
| Import | `apps/server/src/import` | Engine | nginx and CSV parsers to domain and rule records |
| Identity and access | `apps/server/src/{identity,access,projects,tokens,audit}` | Identity | `Principal`, `require(role, project)`, audit writer, `fixtures/access` |
| Web data | `apps/web/src/{api,composables}` | Frontend | Vue Query resources on generated types |
| Web experience | `apps/web/src/{pages,components,layouts,i18n,assets}` | Frontend | Screens, tokens, `en.json` |
| Delivery | `deploy/`, `.github/`, `release.sh`, `Dockerfile`, `docs/guide`, `docs/operations` | Integration | Packages, CI, guides |

Keep modules deep with small interfaces. The redirect listener knows nothing about sessions. Pages know nothing about SQL or WebAuthn wire details.

## Shared changes

- The integration role merges protocol types and regenerates the TypeScript and OpenAPI output. A domain owner proposes the shape, errors and required role with the route.
- The engine role orders migrations. Each migration states what it changes and whether it can run on a database with live data.
- The frontend role owns tokens, shared components and `en.json`. Screens use those components instead of local copies.
- Server results are cached in Vue Query only.

## Parallel work

One git worktree and task branch per implementing subagent, one shared `CARGO_TARGET_DIR` outside the worktrees. Finished task branches merge into an integration branch, worktrees and merged branches are removed at closeout, and Mike merges the integration branch.

## Decisions

Write a short record under `decisions/` for a choice that affects several modules, in the format of the existing records. A record says Adopted only after Mike answered. Relaxing scope, targets, privacy or security is Mike's decision. Routine choices inside a contract are the implementer's.

## Testing

- Correctness from fixtures: `fixtures/rules`, `fixtures/access`, `fixtures/ops02`. Capacity from the generated benchmark workload, kept separate.
- Test through real interfaces: the engine through `Snapshot`, the API through HTTP against a real SQLite file, the UI through Playwright against a running server.
- The DNS checker and the clock are injectable, so lifecycle tests run without real DNS or waiting.
- Before closing a UI milestone, look at every changed screen in light and dark at 1440, 1024, 768 and 390 px, and exercise keyboard focus, menus and error states.

## Completion report

Each handoff states:

- Behavior delivered and files changed.
- Interface, migration or contract changes.
- Checks run and their results, including failed or unavailable ones.
- Evidence locations and fixture revisions.
- Remaining work and the task that consumes this result.

A milestone closes only when every acceptance criterion has evidence. Set its status to complete and link the evidence in the index. A task with placeholders, skipped fixtures or open failures stays in progress.

Commits on the default branch, pushes, releases and any write on ops02 need Mike's go.
