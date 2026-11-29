# Milestone 03 evidence: identity, projects and access

Integration branch `integration/first-release`, merge `4c8ebaa`, 2026-11-29. Rust 1.100.0, macOS arm64.

## Delivered

- Migration `0002_identity.sql` as in the storage contract.
- Passkey registration and usernameless sign-in with `webauthn-rs` 0.6.2, user verification required, several passkeys per user, last one kept, removing a passkey ends its sessions.
- `APEXSSL_PUBLIC_URL` validated at startup (https origin, no path; `http://localhost` only with `--allow-http-localhost`).
- Sessions, the write guard (`Origin` plus `x-apexssl-request: 1`, bearer tokens exempt), invite and recovery links (7 days, 24 hours, single use, 410 with `link_used`, `link_revoked`, `link_expired`), `apexssl invite --admin`, `apexssl recover <email>`.
- Projects, members, admin users and projects, with last-owner and last-admin protection. Project API tokens (`apx_`, digest stored, editor or viewer). Audit log for every write, project and instance scope.
- The `crate::access` interface the domain routes use: `Principal` extractor, `require(db, project_id, AccessRole)`, `admin()`, `actor()`, `audit::record`.

## Checks

| Check | Result |
| --- | --- |
| `cargo fmt`, `clippy -D warnings`, `cargo test --workspace`, `export-types -- --check` | Pass on the integration branch after the merge |
| `fixtures/access/matrix.csv` | 216 rows for identity, project, member, token, audit and admin routes pass, each on a fresh SQLite file through the full router; one deliberately broken role was caught |
| Passkey ceremonies | Registration and sign-in through `webauthn-authenticator-rs` 0.6.2 softpasskey; the server's signature, challenge and user verification checks are the real code |
| Links | Second use and expiry refused, with an injected clock |
| Audit walk | Every identity write route writes one entry |

## Acceptance criteria

| Criterion | Status |
| --- | --- |
| Every access fixture row passes for sessions and tokens | Met for milestone 03 routes; domain, transfer and settings rows belong to milestone 02 |
| Sign-in, invite acceptance and recovery pass in Playwright with a virtual authenticator | Open: needs the milestone 04 screens |
| Links fail on second use and after expiry | Met |
| Last owner cannot be removed or demoted | Met |
| Every write route produces an audit entry | Met for milestone 03 routes; the walk test fails for new write routes without a case, so milestone 02 adds its cases |

## Not verified

- A real browser. `webauthn-rs` adds `mediation: "conditional"` to sign-in options; the milestone 04 sign-in button must drop it.
- The software authenticator cannot store discoverable credentials, so the test lists the credential in `allowCredentials`.
