# Milestone 01: Contracts and fixtures

## Outcome

Every later milestone builds against fixed contracts, pinned sources and fixtures, so no agent invents matching rules, roles or states. The ops02 behavior is captured as a test anyone can run without access to ops02.

## Dependencies and ownership

None. The integration role owns `docs/contracts/`, `fixtures/`, `sources/manifest.json`.

## Work

1. Pin Caddy 2, `webauthn-rs`, `regex`, and the holocron and v1per revisions in [sources/manifest.json](../../sources/manifest.json): version, license, what each contributes. Read Caddy's `on_demand_tls` and admin API docs for the pinned version and record the exact Caddyfile and API calls in the [domain lifecycle contract](../contracts/domain-lifecycle.md).
2. Capture `fixtures/ops02/`: copy `/etc/nginx/conf.d/redirects` (read-only, via barkeep's `ssh ops02`), and generate `expectations.csv` with curl against the live host as the [redirect rules contract](../contracts/redirect-rules.md#ops02-fixture) describes.
3. Write `fixtures/rules/`: small domain and rule sets with expected `Location` for every precedence and normalization case in the contract, including regex captures, prefix remainders, keep-path and keep-query on targets with and without a query.
4. Write `fixtures/access/`: one row per action and role from the [access contract](../contracts/access.md) with the expected outcome, plus the token and non-member cases.
5. List the `/api/v1` resources, their methods, request and response shapes and error codes in `docs/contracts/api.md`, following [0005](../decisions/0005-rest-api-and-generated-types.md).
6. Write the SQLite schema proposal (tables, keys, indexes) into `docs/contracts/storage.md`, covering every record in the contracts and the counters of [0006](../decisions/0006-stats-and-audit.md).

## Acceptance criteria

- `fixtures/ops02/expectations.csv` covers every ops02 domain with apex and `www`, http and https, every map entry, a trailing slash, a query string and an unknown path, and was generated from the live host on a stated date.
- Every precedence and normalization rule in the redirect rules contract has at least one fixture case.
- Every cell of the access matrix has a fixture row.
- The API and storage contracts name every resource and table the briefing's first release needs.
- No doc links an absolute path on Mike's machine.

## Evidence and handoff

Report in `docs/evidence/m01-contracts-and-fixtures.md` with the capture date and command. Hands the rule fixtures and storage contract to 02, the access fixture and API contract to 03 and 04.
