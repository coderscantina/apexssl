# Status

Updated 2026-11-29. Read by agents at the start of a thread; rewrite it before handing back.

## Branches

- `main`: the kickoff docs and the design prototype.
- `integration/first-release`: the integration branch for milestones 01 to 05. Holds milestone 01 (complete), the Cargo workspace and `apps/web` scaffolds, `crates/engine`, and the milestone 03 server (identity, projects, access, tokens, audit). Rust and web checks pass. Mike decides when it merges into `main`.
- Task branches, each in its own worktree under `~/Development/products/apexssl-worktrees/`, running:
  - `task/m04-identity-ui`: sign-in, invite accept, recovery, account, members, tokens, audit and admin screens, plus the Playwright passkey journey that closes milestone 03.
  - `task/m02-redirects`: migration 0003, domain and rule store, live snapshot, redirect and internal listeners, DNS and certificate lifecycle, domain/rule/tester/CSV API, Caddy integration test. Authorization and audit sit behind a stub in `redirects/authz.rs` until identity merges.

## Uncommitted work

This file.

## Running

None in the main checkout. Each subagent stops its own processes.

## Waiting on Mike

See the [milestone index](milestones/README.md): 2 open decisions (user email, certificate failure reason), each with a recommendation.

## Next

1. Merge m02-redirects onto the identity merge (expect conflicts in `state.rs`, `config.rs`, `server.rs`, `main.rs`, protocol routes), replace its `authz.rs` stub with `crate::access` and `audit::record`, add its write routes to the audit walk test, add the admin settings routes.
2. Rest of milestone 02: stats counters and API, nginx importer with the ops02 fixture end to end, benchmark.
3. Wave 3: milestone 04 screens. Wave 4: milestone 05 packaging, stopping before any publish or ops02 write.
