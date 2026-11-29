# Status

Updated 2026-11-29. Read by agents at the start of a thread; rewrite it before handing back.

## Branches

- `main`: the kickoff docs and the design prototype.
- `integration/first-release`: milestones 01, 02 and 03 complete, 04 built and its round 4 settled, 05 packaging merged. 71 Rust tests (Caddy and ops02 replay included), 44 web tests, both Playwright journeys and all 450 access fixture rows pass. Waiting for Mike's go to merge into `main`.
- No task branches, no worktrees.

## Uncommitted work

On `integration/first-release`, checked and waiting for Mike's go to commit:

- Round 4 applied: losing variants and `apps/web/src/lib/reviewVariant.ts` deleted, winners renamed (`StatsOverview`, `InstanceLog`, `ProjectPicker`, `SearchDialog`, `MoveSheet`), their strings and the move sheet's member lookups removed. Search ranking moved to `apps/web/src/lib/search.ts`.
- Tests for `useAuditText`, `byDay`, `lastDays` and search ranking.
- The journeys look at Stats, search, picker, move and instance activity, and the identity journey checks 1024 and 768 px too.
- The zero form of the Stats heading reads "Links with no rule".
- Round 4 rules in `docs/design.md`, evidence in `docs/evidence/m04-admin-ui.md` with new screenshots, `prototype/` deleted.

## Running

None.

## Waiting on Mike

- Commit the work above, then merge `integration/first-release` into `main`. Recommendation: yes to both.
- Close milestone 04 without an owner invite or a domain reaching "Working" in the browser journeys (see the [milestone index](milestones/README.md#open-decisions)). Recommendation: close it.
- Milestone 05 steps that leave this machine: create `coderscantina/apexssl` and push, run `./release.sh` for the first release, a throwaway VM for the fresh-host test, and the ops02 cutover (barkeep rules, a yes for each write).
- Open decisions in the [milestone index](milestones/README.md): user email, certificate failure reason.

## Next

1. Once Mike answers, mark 04 complete in the milestone index.
2. Known gaps in the milestone index (expired session and link cleanup, one cursor style, sequential DNS rechecks).
3. Milestone 05 items 5 to 7 with Mike ([05](milestones/05-release-and-ops02-cutover.md)).
