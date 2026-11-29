# Milestone 02 evidence: redirect engine and Caddy

Integration branch `integration/first-release`, 2026-11-29. Rust 1.100.0, macOS arm64, Caddy v2.11.9 from `scripts/fetch-caddy.sh`.

## Delivered

- `crates/engine`: normalization, precedence and Location building of the redirect rules contract; save-time cleanup and validation; regex rules on `regex-automata` with a per-domain set size limit; a snapshot that rebuilds one domain at a time and skips a domain that does not compile.
- `apps/server`: migration 0003, the domain and rule store, the live snapshot behind `ArcSwap`, the redirect listener (one hop, closed connection for unknown hosts), the internal ask listener, the lifecycle worker (two public resolvers, backoff, TLS handshake certificate check, transfers by TXT record), the domain, rule, tester, CSV, transfer, settings and stats API, hit counters flushed every 5 s and pruned after 13 months, serving the built UI from `APEXSSL_WEB_DIR`.
- `apexssl import nginx` and `apexssl export`, `deploy/Caddyfile`, `tools/bench`.

## Acceptance criteria

| Criterion | Evidence |
| --- | --- |
| Every row of `fixtures/ops02/expectations.csv` passes through Caddy plus `apexssl` after `apexssl import nginx` | `apps/server/tests/ops02.rs`: 4,082 rows, 4,046 identical, 36 intended differences (28 one hop instead of two, 8 without a bare `?`), 0 failed |
| Every case in `fixtures/rules/` passes | `crates/engine/tests/fixtures.rs`: 138 cases and 31 refusals in 8 files |
| The ask endpoint answers 404 for unknown and `pending_dns` domains and 200 once `issuing` | `apps/server/tests/domains.rs` and the real-Caddy test in `apps/server/tests/caddy.rs` |
| A rule edit is live in under 1 s | `apps/server/tests` (rule edit test against the live snapshot) |
| Counters survive a restart within one flush interval | `apps/server/tests/stats.rs`; fails with the shutdown flush removed |
| The benchmark meets the targets on the developer machine | [m02-benchmark.md](m02-benchmark.md): startup 3.15 s, RSS 41 to 49 MB at 100,000 rules, HTTP p99 0.98 ms at 100,000 rules; HTTP p99 at 1,000,000 rules met in three runs and missed (4.9 ms) under load 7 to 15 from other applications. Milestone 05 measures on ops02 |

Checks on the integration branch: `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` (71 passed, Caddy and ops02 tests ran), `export-types -- --check`, all 450 rows of `fixtures/access/matrix.csv`.

## Not verified

- Real DNS through the public resolvers and a real Let's Encrypt certificate; tests use a fake resolver and Caddy's internal CA.
- Memory on Linux with glibc malloc; all numbers are macOS.
