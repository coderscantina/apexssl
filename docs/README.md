# ApexSSL development handoff

Build a self-hosted redirect manager for apex domains: Caddy issues certificates on demand, a Rust service answers every request with one redirect, and a Vue admin UI lets operators and their clients onboard domains and maintain rules. The first install replaces the nginx redirect host ops02.

## Read in this order

1. [Technical briefing](technical-briefing.md): scope, architecture, compatibility, security, targets, release.
2. [Redirect rules contract](contracts/redirect-rules.md): how a request becomes a `Location`, and the ops02 fixture.
3. [Domain lifecycle contract](contracts/domain-lifecycle.md): onboarding states, DNS checks, the ask endpoint.
4. [Access contract](contracts/access.md): principals, roles, invites, refusals.
5. [API contract](contracts/api.md) and [storage contract](contracts/storage.md): every route, error code and table.
6. [Milestone index](milestones/README.md): dependency order, parallel work, briefs.
7. [Development workflow](development-workflow.md): ownership, shared interfaces, completion evidence.
8. [Design rules](design.md) for any UI work.
9. [Decisions](decisions/): the records behind the briefing. Read the ones your milestone links.

## Requirements that drive the design

| Constraint | Consequence |
| --- | --- |
| Certificates for any domain a client adds, without config edits | Caddy on-demand TLS with an ask endpoint ([0001](decisions/0001-caddy-on-demand-tls.md)) |
| No certificate for domains nobody controls | Ask answers yes only after the DNS check ([domain lifecycle](contracts/domain-lifecycle.md)) |
| Clients manage their own redirects, nothing else | Projects with owner, manager, editor, viewer ([0003](decisions/0003-projects-and-roles.md)) |
| Public product without email or IdP | Passkeys with invite and recovery links ([0002](decisions/0002-passkeys-and-invites.md)) |
| p99 under 2 ms on a 1 GB host | In-memory snapshot, counters flushed in batches, no SQLite on the redirect path |
| ops02 must keep every redirect | `fixtures/ops02` gates the engine, the importer and the cutover |
| No personal data | Daily counters only ([0006](decisions/0006-stats-and-audit.md)) |

## References

Pinned in [sources/manifest.json](../sources/manifest.json):

- **holocron**: workspace layout, sessions, invites, generated contracts, release script, docs workflow.
- **v1per**: the same template and design rules, as a reference only. It is AGPL, so no code is copied from it.
- **Caddy**: on-demand TLS and the admin API.

## Evidence and status

Reports go under `evidence/` as `mNN-<slug>.md`, with screenshots in `evidence/mNN/`. A report states the source revision, command, fixture, machine, versions, result and what was not verified. Secrets and large workloads stay outside Git. Where the work stands is in [STATUS.md](STATUS.md).
