# 0001: Caddy terminates TLS with on-demand certificates

Status: Adopted by Mike on 2026-11-29

## Problem

Every domain needs a valid certificate on the apex and `www`, issued as soon as DNS points at the instance and renewed without anyone looking. On ops02 this is certbot with two different setups plus a custom timer script.

## Constraints

- Issuance must not need a restart or config edit per domain.
- An unknown domain must never get a certificate, or anyone could point DNS at the instance and burn Let's Encrypt rate limits.
- Certificate handling is the riskiest part of the product to write ourselves.

## Choice

Caddy 2 listens on 80 and 443 with `on_demand_tls`, whose `ask` hook calls `GET /internal/tls-allowed` on the `apexssl` localhost listener (see the [domain lifecycle contract](../contracts/domain-lifecycle.md#the-ask-endpoint)). Caddy reverse-proxies every request to the redirect listener and keeps the `Host` header. The Caddyfile is static and ships with the release. ApexSSL reads certificate state with a TLS handshake against Caddy on localhost; Caddy's admin API has no per-domain certificate state (see the [Caddy integration](../contracts/domain-lifecycle.md#caddy-integration)).

## Rejected alternatives

- **ACME inside the Rust binary** (rustls plus an ACME crate). One process, but we would own issuance, renewal, OCSP, retries and hot certificate reloads.
- **certbot plus generated nginx config.** What ops02 does today. Needs config writes and reloads per domain.
- **Traefik.** Owns 80 and 443 on the Coolify hosts already, but has no ask hook, so every domain would need a router written to its config.

## Consequences

- Two processes to install and supervise. The systemd and compose packaging ship both.
- The Caddyfile and the Caddy version are part of the release and are pinned in [sources/manifest.json](../../sources/manifest.json).
- A certificate issues on the first TLS handshake after the ask says yes. ApexSSL triggers that handshake itself when a domain turns `issuing`.

## Affected contracts

[Domain lifecycle](../contracts/domain-lifecycle.md), [technical briefing architecture](../technical-briefing.md#architecture).
