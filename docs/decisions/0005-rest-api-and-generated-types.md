# 0005: Plain REST API with generated TypeScript and OpenAPI

Status: Adopted by Mike on 2026-11-29

## Problem

The UI and API tokens use one JSON API. Its types must not drift between Rust and Vue.

## Constraints

- About ten resources: session, passkeys, users, invites, projects, members, tokens, domains, rules, stats, audit.
- Clients' CI pushes rule lists, so the API needs a published schema.

## Choice

- axum routes per resource under `/api/v1`, for example `GET /api/v1/projects/{id}/domains`, `PUT /api/v1/domains/{id}/rules` (bulk replace for CSV and CI), `POST /api/v1/domains/{id}/test`.
- Errors are `{ "error": { "code", "message", "field"? } }` with the status codes of the access contract.
- Request and response types live in `crates/protocol`. ts-rs writes `apps/web/src/generated/*.ts`, schemars writes `crates/protocol/openapi.json`. `cargo run -p apexssl-protocol --bin export-types -- --check` fails on drift and runs in CI.
- Lists that can be long (rules, unmatched paths, audit) are cursor paginated.

## Rejected alternatives

- **Holocron's command registry** (`/api/commands/{name}`). Consistent with holocron, but its envelope, idempotency keys and registry are machinery a small CRUD API does not need.
- **Hand-written TS types.** Drift.

## Consequences

- Generated files are never edited by hand.
- Breaking changes to `/api/v1` after the first release need a new version prefix.

## Affected contracts

All three contracts expose their data through this API.
