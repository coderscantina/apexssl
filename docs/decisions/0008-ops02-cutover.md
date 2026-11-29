# 0008: Replace nginx on ops02 in place

Status: Adopted by Mike on 2026-11-29

## Problem

ops02 serves 9 redirect domains today. DNS for all of them points at its IP, spread across several registrars.

## Constraints

- No DNS changes at registrars.
- A rollback must take seconds.
- 1 GB of RAM.

## Choice

Install Caddy and `apexssl` next to nginx, import with `apexssl import nginx /etc/nginx/conf.d/redirects`, run the ops02 fixture against `apexssl` on its localhost port, then stop nginx and start Caddy. Rollback is stopping Caddy and starting nginx. nginx and certbot stay installed but disabled for 30 days, then are removed. Every step is a write on ops02 and needs Mike's yes at the time (barkeep rules).

## Rejected alternatives

- **New host and DNS switch per domain.** Cleaner, but needs registrar access for every client.
- **Container on ops01.** Traefik owns 80 and 443 there.

## Consequences

- Caddy issues new certificates for every domain at cutover, 9 domains, far below Let's Encrypt limits. The old certbot certificates stay on disk for rollback.
- Milestone 05 owns the runbook and its evidence.

## Affected contracts

[Redirect rules, ops02 fixture](../contracts/redirect-rules.md#ops02-fixture).
