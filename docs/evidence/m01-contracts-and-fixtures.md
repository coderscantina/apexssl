# Milestone 01 evidence: contracts and fixtures

Integration branch `integration/first-release`, 2026-11-29.

## Delivered

| Item | Where | Evidence |
| --- | --- | --- |
| Source pins | `sources/manifest.json` | Caddy v2.11.9 (`0d98caea58f7`), `webauthn-rs` 0.6.2 (MPL-2.0), `regex` 1.13.2 (MIT OR Apache-2.0), looked up on GitHub and crates.io |
| Caddy integration | `docs/contracts/domain-lifecycle.md#caddy-integration` | The Caddyfile passed `caddy fmt` and `caddy validate` on v2.11.9 and was run with Caddy's internal CA against a stand-in upstream: one-hop http, empty reply for unknown http hosts, TLS alert 80 for unknown SNI, 404 on stray ACME paths, ask called with `?domain=` |
| ops02 fixture | `fixtures/ops02/` | Config copied read-only from ops02 (checksums match the host). `expectations.csv`: 4,082 requests, all 301, all 813 map entries on apex and www, http and https. Capture command in its README |
| Rule fixtures | `fixtures/rules/` | 7 files, 88 cases and 3 save-time refusals, worked out by hand from the contract |
| Access fixture | `fixtures/access/` | 450 rows: 50 calls by 9 principals, with request bodies. Every path exists in `api.md`, the lowest allowed role per call matches it |
| API contract | `docs/contracts/api.md` | 69 routes, 21 error codes, pagination, CSV format, audit actions |
| Storage contract | `docs/contracts/storage.md` | 18 tables in `0002_identity` (10) and `0003_redirects` (8); the SQL loaded in SQLite 3.54 and cascades, the counter upsert and three constraint violations behaved as written |

## Contract changes made during integration

- The ops02 capture showed nginx matching paths decoded, slash-merged and ignoring ASCII case. The redirect rules contract now matches the same way, keeps the received path for keep-path, settles the cases it left open, and lists four intended differences from ops02 (one hop on http, no bare `?`, no extra headers, unknown https hosts fail at TLS).
- Caddy's admin API reports no certificate state, so certificate state comes from a TLS handshake against Caddy (decision 0001 updated). `cert_failed` shows what the check found, not Caddy's ACME error.
- Listener names follow the scaffold code: `APEXSSL_ADMIN_ADDR`, `APEXSSL_REDIRECT_ADDR`, and the ask endpoint on its own `APEXSSL_INTERNAL_ADDR` listener that Caddy never proxies.
- The access contract records five role choices the matrix left open. The CSV format gains an optional `enabled` column.

## Acceptance criteria

| Criterion | Status |
| --- | --- |
| A new agent gets the same sources without Mike's paths | Met: pins and repository URLs in the manifest, no absolute paths (link check clean) |
| Every public collection surface has positive and negative fixtures | Met for redirects (`fixtures/ops02`, `fixtures/rules`) and access (`fixtures/access`) |
| Every precedence and normalization rule has a case | Not yet: the contract revision above added rules (full decoding, slash merging, ASCII case folding, received path for keep-path, save-time refusals) that `fixtures/rules` does not cover, and some cases assume case-sensitive matching. The wave 2 engine task updates them |
| Every access matrix cell has a row | Met |
| API and storage contracts cover the first release | Met; routes left out on purpose are listed in the m01-contracts handoff (email change, leaving a project, token expiry, project-wide stats, served OpenAPI) |
| No absolute links | Met |

## Not verified

- A real ACME failure against Caddy; the handshake behavior on failed issuance comes from Caddy's docs and source.
- `webauthn-rs` usage in `storage.md` was read from the 0.6.2 source, not compiled.
- The ops02 capture ran from one machine over IPv4 only.
