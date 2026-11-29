# Status

Updated 2026-11-29. Read by agents at the start of a thread; rewrite it before handing back.

## Branches

- `main` on GitHub (`coderscantina/apexssl`, public): milestones 01 to 04 complete, 05 in progress. Latest release `v26.11.29.3-ea4edcd`. 85 Rust tests, 46 web tests and both Playwright journeys pass, CI green.
- `integration/first-release`: same as `main` (local only, can be deleted).
- No task branches, no worktrees.

## Uncommitted work

None.

## Running

None. The fresh-host test VM on Scaleway is deleted, b10cks.dev is back on Namecheap parking.

## Waiting on Mike

- Make the ghcr.io package public (github.com/orgs/coderscantina/packages/container/apexssl/settings, Change visibility). Until then the compose install fails for anyone else.
- Keyset paging: a rule whose hits rise past the page boundary between two requests is not shown in that walk (no row repeats, unchanged rows are never skipped). Recommendation: accept, the API contract says so.
- The ops02 cutover evening (decision 0008, a yes for each write on ops02).
- Two open dependabot PRs (actions group, web group).

## Next

1. ops02 cutover per [0008](decisions/0008-ops02-cutover.md): write `docs/operations/ops02-cutover.md`, rehearse the rollback, run `fixtures/ops02/expectations.csv` against the live host, then measure the targets (milestone 05 items 6 and 7).
2. Known gaps in the [milestone index](milestones/README.md).
