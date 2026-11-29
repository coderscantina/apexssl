# Status

Updated 2026-11-29. Read by agents at the start of a thread; rewrite it before handing back.

## Branches

- `main`: the kickoff docs and the design prototype (2 commits).
- `integration/first-release`: the integration branch for milestones 01 to 05. Task branches merge here in waves; Mike decides when it merges into `main`.
- Wave 1 task branches, each in its own worktree, running:
  - `task/m01-fixtures`: ops02 config and expectations, rule fixtures (milestone 01, items 2 and 3).
  - `task/m01-contracts`: API, storage and access contracts, Caddy integration, source pins (milestone 01, items 1, 4, 5, 6).
  - `task/m02-scaffold`: Cargo workspace, `apexssl serve` with `/health`, protocol export with drift check, migration 0001.
  - `task/m04-web-scaffold`: `apps/web` with holocron primitives, bold tokens, the app frame.

## Uncommitted work

This file.

## Running

None in the main checkout. Each wave 1 subagent stops its own processes.

## Waiting on Mike

- Install Caddy on this Mac for wave 2 (`brew install caddy`). Milestone 02 tests the ask endpoint and the ops02 fixture through a real Caddy. Recommendation: yes.

## Next

1. Merge wave 1 in order: m01-contracts, m01-fixtures, m02-scaffold, m04-web-scaffold.
2. Wave 2: milestone 02 (engine, redirect listener, domains and DNS, stats, importer) and milestone 03 (passkeys, invites, access, tokens, audit) in parallel, migrations 0002 (identity) and 0003 (redirects) as reserved in `docs/contracts/storage.md`.
3. Wave 3: milestone 04 screens. Wave 4: milestone 05 packaging, stopping before any publish or ops02 write.
