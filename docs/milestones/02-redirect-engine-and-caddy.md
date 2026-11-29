# Milestone 02: Redirect engine and Caddy

## Outcome

`apexssl serve` behind Caddy answers every ops02 fixture request correctly from an imported nginx config, issues certificates only for known domains, counts hits, and meets the latency, startup and memory targets in a local benchmark.

## Dependencies and ownership

Requires 01. The engine role owns the workspace scaffold (`Cargo.toml`, `apps/server/src/{main,config,db}.rs`, `apps/server/migrations/`), `crates/engine`, `apps/server/src/{redirect,domains,dns,stats,import}`, `deploy/Caddyfile`. Migrations are shared with 03: the engine role integrates them.

## Work

1. Scaffold the Cargo workspace like holocron: `apps/server` (binary `apexssl`), `crates/engine`, `crates/protocol`, clap config with `APEXSSL_*` env, tracing, sqlx migrations at start, `/health`. Add `rust-toolchain.toml` pinning the stable version holocron uses.
2. `crates/engine`: the domain and rule snapshot, normalization, precedence and Location building of the [redirect rules contract](../contracts/redirect-rules.md). Pure and synchronous, tested against `fixtures/rules/`.
3. Redirect listener on localhost: snapshot behind `ArcSwap`, per-domain rebuild on write, closes connections for unknown hosts.
4. The ask endpoint and the domain lifecycle: DNS checks with public resolvers and backoff, self-request on `issuing`, certificate state from a TLS handshake against Caddy, per the [domain lifecycle contract](../contracts/domain-lifecycle.md).
5. Hit counters and the flusher of [0006](../decisions/0006-stats-and-audit.md), daily pruning.
6. `apexssl import nginx <dir> [--project] [--dry-run]` and CSV import and export. Import `fixtures/ops02/` and pass `expectations.csv` end to end through Caddy on a local test setup (Caddy's internal CA instead of Let's Encrypt).
7. Domain and rule API routes and their protocol types, with `export-types -- --check`. Authorization calls go through the `access` interface from 03; until it lands, a stub that allows everything, behind a test that fails once 03's real check is wired.
8. Benchmark binary in `crates/engine/benches` or `tools/`: 10,000 domains, 1,000,000 rules, a generated request mix. Record p99, startup and RSS.

## Acceptance criteria

- Every row of `fixtures/ops02/expectations.csv` passes through Caddy plus `apexssl` locally after `apexssl import nginx fixtures/ops02/redirects`.
- Every case in `fixtures/rules/` passes in the engine's unit tests.
- The ask endpoint answers 404 for an unknown domain and for a domain in `pending_dns`, and 200 once it is `issuing`, tested.
- A rule edit through the API is live in under 1 s, tested.
- Counters survive a restart within one flush interval, tested.
- The benchmark meets the [targets](../technical-briefing.md#targets) on the developer machine, with the machine named in the report.

## Evidence and handoff

Report in `docs/evidence/m02-redirect-engine-and-caddy.md` with benchmark output. Hands the domain, rule, stats and test API to 04 and the packaged service to 05.
