# Implementation milestones

Milestone 01 is nearly complete; the workspace scaffolds of 02 and 04 are merged. Mark a milestone complete only after its acceptance criteria pass and an evidence report is linked here. The [technical briefing](../technical-briefing.md) owns product scope. The [workflow](../development-workflow.md) defines ownership and handoffs.

## Sequence and gates

| ID | Milestone | Dependencies | Owner | Status |
| --- | --- | --- | --- | --- |
| 01 | [Contracts and fixtures](01-contracts-and-fixtures.md) | None | Integration | Complete: [evidence](../evidence/m01-contracts-and-fixtures.md) |
| 02 | [Redirect engine and Caddy](02-redirect-engine-and-caddy.md) | 01 | Engine | Complete: [evidence](../evidence/m02-redirect-engine-and-caddy.md) |
| 03 | [Identity, projects and access](03-identity-projects-and-access.md) | 01 | Identity | Complete: [evidence](../evidence/m03-identity-projects-and-access.md) |
| 04 | [Admin UI](04-admin-ui.md) | 01; integration needs 02 and 03 | Frontend | Acceptance met except two journey items waiting on Mike (owner invite, onboarding to active in the browser): [evidence](../evidence/m04-admin-ui.md) |
| 05 | [Release and ops02 cutover](05-release-and-ops02-cutover.md) | 02, 03, 04 | Integration | In progress: packaging, CI, release script, community files and guide merged; push, first release, fresh-host test and ops02 cutover wait for Mike |

02 and 03 run in parallel once 01 lands. 04 starts with the design review and the app shell on generated types right after 01, and wires each screen as its API from 02 or 03 lands. 05 is the integrated release gate.

## Open decisions

Waiting for Mike.

- Close 04 without an owner invite or a domain reaching "Working" in the browser journeys. The owner invite uses the same sheet and accept page as the editor invite, and reaching `issuing` is tested against real Caddy in `apps/server/tests/caddy.rs`; a browser journey to active needs a DNS override in the test server. Recommendation: close it. [Evidence](../evidence/m04-admin-ui.md).
- Users carry a required, unique email (shown on invite accept, used by `apexssl recover`, never mailed). Recommendation: keep it. [Storage contract](../contracts/storage.md).
- A failed certificate shows what ApexSSL's own check found, not Caddy's ACME error, which is only in Caddy's log. Recommendation: ship that way; parsing Caddy's log is not a stable interface. [Domain lifecycle](../contracts/domain-lifecycle.md#failure-reason).


## Known gaps

Found by agents and waiting for a task. Remove a line when it's fixed.

- The daily job prunes counters only; expired sessions, challenges, invites and recovery links are not deleted yet (`storage.md` asks for it).
- Domain and rule lists page with offset cursors, identity lists with id cursors; `redirects/body.rs` and `query.rs` duplicate `access::Body` and `Paging`. Unify in one change.
- No `apexssl backup` command: backups use `sqlite3 ... VACUUM INTO` as the guide shows.
- The musl default allocator may cost p99 under concurrency; measure on ops02 and switch to mimalloc if it misses.
- A counter flush that fails on a database error drops those seconds of counts with an error log, the same loss 0006 accepts for a crash.
- DNS rechecks run one domain at a time; after a public IP change with 10,000 domains the full recheck takes minutes.
