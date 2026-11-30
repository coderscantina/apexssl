# Technical briefing

Revision 1, agreed with Mike on 2026-11-29. Nothing described here is built or measured yet.

## Product contract

ApexSSL is a self-hosted redirect manager for apex ("naked") domains and other hosts that only redirect. An operator points a domain's DNS at the instance, and ApexSSL gets it a certificate and answers every request with one redirect straight to the final URL. It replaces hand-written nginx vhosts, certbot runs and redirect map files.

**Audience.** Operators who run redirects for themselves and for clients: agencies, freelancers, small hosting teams. The operator installs one instance. Clients join through invite links and manage only their own projects. The first install replaces Coder's Cantina's nginx host ops02.

**Runtime shape.** Two processes on one host: Caddy terminates TLS and asks ApexSSL before issuing a certificate, then proxies every request to the `apexssl` service on localhost. The service holds the rule set in memory, answers redirects, serves the admin UI and its JSON API, and keeps everything in one SQLite file. See [0001](decisions/0001-caddy-on-demand-tls.md).

**The first release includes:**

- Redirects per domain: a default target, exact path maps, prefix rules and regex rules with captures, each with keep-path and keep-query flags and status 301, 302, 307 or 308. Matching semantics live in [the redirect rules contract](contracts/redirect-rules.md).
- One redirect hop per request, for http and https, apex and `www`.
- Domain onboarding in the style of Vercel: the UI shows the DNS records to set, rechecks them live, and the certificate follows once DNS points at the instance. Ownership moves between projects with a TXT record. States live in [the domain lifecycle contract](contracts/domain-lifecycle.md).
- Projects that own domains, with an instance admin and per-project owner, manager, editor and viewer roles. The permission matrix lives in [the access contract](contracts/access.md).
- Passkey-only sign-in. Invite links for new users, recovery links for users who lost every passkey, several passkeys per user. See [0002](decisions/0002-passkeys-and-invites.md).
- Project API tokens scoped to one role, using the same JSON API as the UI.
- A URL tester that shows which rule matches and the resulting `Location`.
- CSV import and export of rules, and `apexssl import nginx <dir>` for existing nginx redirect configs.
- Daily hit counters per rule and per domain, and the top unmatched paths, kept for 13 months.
- An audit log per project: actor, time, before and after of every write.
- Admin UI in English (i18n wired, one catalog), light and dark theme.
- The `apexssl` CLI: `serve`, `invite`, `recover`, `import nginx`, `export`, `check`.
- Linux binaries for amd64 and arm64 with a systemd unit and Caddyfile, and a container image with a compose file.

**Out of scope for the first release:**

- Serving content, proxying to apps, or anything other than redirects.
- Passwords, TOTP, email delivery of any kind, SSO or OIDC.
- Several instances sharing data, clustering, multi-region, SaaS billing.
- DNS provider APIs (ApexSSL tells the user what to set, it never edits DNS).
- Wildcard certificates and DNS-01 challenges.
- Per-request logs, IP addresses, user agents, referrers.
- Locales other than English.
- Rule scheduling, A/B splits, geo or device targeting.

## Architecture

**Stack.** Copied from holocron and v1per, at their versions when milestone 02 scaffolds the workspace:

- Rust edition 2024, axum 0.8, tokio, sqlx 0.9 with SQLite and embedded migrations, clap 4 with env, tracing, `webauthn-rs` for passkeys, `regex-automata` for regex rules, ts-rs and schemars for generated contracts.
- Vue 3.5, vue-router, Vite, Tailwind 4, reka-ui, @tanstack/vue-query, vue-i18n, oxlint, vitest, Playwright. Bun as package manager.
- Caddy 2 with on-demand TLS, pinned in [sources/manifest.json](../sources/manifest.json).

**Process model.**

```
:80, :443 ──► Caddy ── on_demand_tls ask ──► apexssl  GET /internal/tls-allowed?domain=
                 └──── reverse_proxy (Host kept) ──► apexssl  redirect listener (127.0.0.1)
admin host ──► Caddy ──────────────────────────► apexssl  UI and /api (same process)
```

- The redirect path never touches SQLite. It reads an immutable rule snapshot behind an `ArcSwap`. A write commits to SQLite, rebuilds the snapshot for the changed domain and swaps it.
- Hit counters are atomic per rule in memory and flushed to SQLite in batches every few seconds.
- A background task rechecks DNS for domains that are not active yet (see the lifecycle contract).
- The admin UI is served from a directory by the same binary, like holocron, on its own hostname.

**Template patterns.**

| Template pattern (holocron, v1per) | ApexSSL |
| --- | --- |
| Workspace `apps/server`, `apps/web`, `crates/*` | Same: `apps/server` (binary `apexssl`), `apps/web`, `crates/protocol`, `crates/engine` |
| Operation registry at `/api/commands/{name}` | Not copied. Plain REST resources, see [0005](decisions/0005-rest-api-and-generated-types.md) |
| ts-rs types and OpenAPI with `export-types -- --check` | Copied |
| sqlx migrations embedded, run at start | Copied, one SQLite file |
| Opaque session cookie, Origin check, request marker header | Copied |
| Single-use invite codes without email | Copied, as links |
| Password, TOTP, recovery codes, secret encryption | Replaced by passkeys |
| Teams, sites, site roles | Projects, domains, project roles |
| CalVer `release.sh`, gitmoji changelog, CI jobs | Copied, see [0007](decisions/0007-distribution-and-release.md) |
| Kit-derived UI primitives and design docs | Copied, see [design](design.md) |
| DuckDB, replay store, setup wizard, MCP, shares | Not copied |

## Data and compatibility

- **Storage.** One SQLite file in the data directory holds users, passkeys, invites, sessions, projects, memberships, tokens, domains, rules, daily counters and the audit log. Caddy keeps its own certificate storage. Backup is a copy of the SQLite file (online backup API) plus Caddy's data directory.
- **Import.** `apexssl import nginx <dir>` (needs `APEXSSL_PUBLIC_URL` so it can refuse the admin host) reads `server_name` and `return 301` server blocks and `map` files with their `include`s, and `--dry-run` prints the result. CSV import and export use the format in the [API contract](contracts/api.md), with an optional `enabled` column so a round trip keeps disabled rules. Both are idempotent per domain.
- **What must keep working on ops02.** Every redirect in the [ops02 fixture](contracts/redirect-rules.md#ops02-fixture) answers with the same status and `Location` after cutover, for http and https, apex and `www`. The fixture is captured in milestone 01.

## Security and privacy

- Passkeys only. No password, so no password storage, reset or leak. Invite, recovery and session tokens have at least 128 random bits and are stored as SHA-256 digests. Invite and recovery links are single use and expire (default 7 days and 24 hours).
- The first admin comes from `apexssl invite --admin` on the host. There is no default account.
- Sessions are an HttpOnly, Secure, SameSite=Lax cookie. Writes from the browser need an Origin matching the admin URL plus a request marker header. API tokens use `Authorization: Bearer`.
- Every API call is authorized against the access contract on the server. The UI hides what a role cannot do, but never decides it.
- The `ask` endpoint only listens on localhost and answers yes only for domains in state Active or Issuing. An unknown domain gets no certificate, which keeps ApexSSL from being used to burn Let's Encrypt rate limits.
- Regex rules use `regex-automata` (linear time). Patterns have a length limit, compile at save time, and a domain's set has a size limit.
- No per-request personal data is stored. Counters hold rule, domain, day and count. Unmatched paths are stored as path strings with counts, and the query string is dropped.
- Nothing secret goes into the repo, fixtures or evidence. The ops02 fixture holds public redirect data only.

## Targets

Measured on ops02 (Scaleway STARDUST1-S, 1 vCPU, 1 GB RAM) in milestone 05. Microbenchmarks in milestone 02 run on any machine.

| Target | Value |
| --- | --- |
| Redirect latency inside `apexssl`, Caddy excluded | p99 under 2 ms at 1,000 requests per second |
| Startup with 10,000 domains and 1,000,000 rules | Snapshot loaded in under 5 s |
| Service memory with 100,000 rules | RSS under 64 MB |
| Rule edit to live | Under 1 s |
| Unknown host | Connection closed (nginx 444 behavior) |

## Release

- MIT license.
- CalVer `YY.M.D`, a second release on the same day is `YY.M.D.2`. `release.sh` as in holocron.
- GitHub releases with static linux binaries for amd64 and arm64, a systemd unit and Caddyfile, and a multi-arch image on ghcr.io with a compose file that uses the official Caddy image. See [0007](decisions/0007-distribution-and-release.md).
- Repo `coderscantina/apexssl`, with the house community files (README, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CHANGELOG).
