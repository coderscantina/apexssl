# Status

Updated 2026-11-29. Read by agents at the start of a thread; rewrite it before handing back.

## Branches

- `main`: the kickoff docs and the design prototype.
- `integration/first-release`: the integration branch for milestones 01 to 05. Milestones 01 and 03 are complete; 02 has everything incl. the importer, the ops02 replay (0 failed rows) and the benchmark, which misses the memory target; 04 has every main screen (Home, Domains, onboarding, Rules, identity, members, settings) with two Playwright journeys. 64 Rust tests, 35 web tests and both e2e journeys pass. Mike decides when it merges into `main`.
- Task branches, each in its own worktree under `~/Development/products/apexssl-worktrees/` (or `~/.t3/worktrees/apexssl/`), running:
  - `task/m02-regex`: regex memory (176 MB measured, 64 MB target at 100,000 rules), refuse regex sets that don't compile, skip a bad domain at startup, no-op rule replace without audit, importer refuses the admin host, benchmark rerun.

## Uncommitted work

This file.

## Running

None in the main checkout. Each subagent stops its own processes.

## Waiting on Mike

See the [milestone index](milestones/README.md): 2 open decisions (user email, certificate failure reason), each with a recommendation.

## Next

1. Merge m02-regex, rerun the benchmark on an idle machine, write the milestone 02 evidence and close it.
2. Round 4 is published (https://claude.ai/artifact/HS3uGuXFs2kkPPKjw4PPKo); the variants are merged behind `?v=b` (`apps/web/src/lib/reviewVariant.ts`). Apply Mike's scores, remove the losing variants, close milestone 04 with the screenshot pass.
3. Packaging is merged. The remaining milestone 05 steps need Mike: pushing to GitHub, the first release, the fresh-host test on a throwaway VM, and the ops02 cutover (barkeep rules, a yes for each write).
