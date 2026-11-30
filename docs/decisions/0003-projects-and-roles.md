# 0003: Projects own domains, with an instance admin and three project roles

Status: Adopted by Mike on 2026-11-29, amended 2026-11-30 with the manager role

## Problem

One instance serves domains for several clients. Each client should see and change only their own domains, and some client users should only read.

## Constraints

- Simple enough to explain on one screen.
- API tokens for a client's CI must not reach other projects or instance settings.

## Choice

An instance admin role, and per project the roles owner, editor and viewer. Project API tokens carry editor or viewer. The full matrix is the [access contract](../contracts/access.md).

Amended on 2026-11-30, at Mike's request: a fourth project role, manager, between editor and owner. A manager adds, transfers and removes domains but cannot see or change people, tokens or the audit log, for someone who registers domains for a client without managing the client's team.

## Rejected alternatives

- **Two project roles** (manager, viewer). Clients who maintain rule lists should not be able to add domains or invite people.
- **Fine-grained permissions and custom roles.** More UI and more tests for no request we have.

## Consequences

- Every API handler takes a resolved principal and a required role. The server module `access` owns that check.
- Project names stay hidden from non-members (404, not 403).

## Affected contracts

[Access](../contracts/access.md).
