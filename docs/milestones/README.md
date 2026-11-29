# Implementation milestones

Milestone 01 is nearly complete; the workspace scaffolds of 02 and 04 are merged. Mark a milestone complete only after its acceptance criteria pass and an evidence report is linked here. The [technical briefing](../technical-briefing.md) owns product scope. The [workflow](../development-workflow.md) defines ownership and handoffs.

## Sequence and gates

| ID | Milestone | Dependencies | Owner | Status |
| --- | --- | --- | --- | --- |
| 01 | [Contracts and fixtures](01-contracts-and-fixtures.md) | None | Integration | Complete: [evidence](../evidence/m01-contracts-and-fixtures.md) |
| 02 | [Redirect engine and Caddy](02-redirect-engine-and-caddy.md) | 01 | Engine | In progress: engine, domains, listeners, lifecycle and Caddy test merged; stats, importer and benchmark open |
| 03 | [Identity, projects and access](03-identity-projects-and-access.md) | 01 | Identity | Complete: [evidence](../evidence/m03-identity-projects-and-access.md) |
| 04 | [Admin UI](04-admin-ui.md) | 01; integration needs 02 and 03 | Frontend | In progress: scaffold and identity screens merged |
| 05 | [Release and ops02 cutover](05-release-and-ops02-cutover.md) | 02, 03, 04 | Integration | Pending |

02 and 03 run in parallel once 01 lands. 04 starts with the design review and the app shell on generated types right after 01, and wires each screen as its API from 02 or 03 lands. 05 is the integrated release gate.

## Open decisions

Waiting for Mike.

- Users carry a required, unique email (shown on invite accept, used by `apexssl recover`, never mailed). Recommendation: keep it. [Storage contract](../contracts/storage.md).
- A failed certificate shows what ApexSSL's own check found, not Caddy's ACME error, which is only in Caddy's log. Recommendation: ship that way; parsing Caddy's log is not a stable interface. [Domain lifecycle](../contracts/domain-lifecycle.md#failure-reason).


## Known gaps

Found by agents and waiting for a task. Remove a line when it's fixed.
