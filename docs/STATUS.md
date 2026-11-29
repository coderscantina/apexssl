# Status

Updated 2026-11-29. Read by agents at the start of a thread; rewrite it before handing back.

## Branches

- `main`: the kickoff docs and the design prototype.
- `integration/first-release`: milestones 01, 02 and 03 complete, 04 built with round 4 variants behind `?v=b`, 05 packaging merged. 71 Rust tests (Caddy and ops02 replay included), 35 web tests, both Playwright journeys and all 450 access fixture rows pass. Waiting for Mike's go to merge into `main`.
- No task branches, no worktrees.

## Uncommitted work

None besides this file.

## Running

None.

## Waiting on Mike

- Merge `integration/first-release` into `main`. Recommendation: yes, after the round 4 ratings.
- Round 4 ratings: https://claude.ai/artifact/HS3uGuXFs2kkPPKjw4PPKo (Stats, picker, Cmd+K, instance activity, move). Also confirm the search button in the top bar.
- Milestone 05 steps that leave this machine: create `coderscantina/apexssl` and push, run `./release.sh` for the first release, a throwaway VM for the fresh-host test, and the ops02 cutover (barkeep rules, a yes for each write).
- Open decisions in the [milestone index](milestones/README.md): user email, certificate failure reason.

## Next

1. Apply the round 4 scores: delete the losing variants and `apps/web/src/lib/reviewVariant.ts`, write the rules into `docs/design.md`, add tests for `useAuditText`, `lastDays` and search ranking, then the full screenshot pass at 1440, 1024, 768 and 390 px and close milestone 04 ([04](milestones/04-admin-ui.md)).
2. Known gaps in the milestone index (expired session and link cleanup, one cursor style, sequential DNS rechecks).
3. Milestone 05 items 5 to 7 with Mike ([05](milestones/05-release-and-ops02-cutover.md)).
