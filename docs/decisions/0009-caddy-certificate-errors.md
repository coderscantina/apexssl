# 0009: Read certificate errors from Caddy's log

Status: Adopted by Mike on 2026-11-29

## Problem

A domain in `cert_failed` should say why: a CAA record, a rate limit, a failed challenge. A failed TLS handshake carries no reason, and stock Caddy exposes the ACME error only in its log, under the loggers `tls.obtain` and `tls.issuance.acme`.

## Constraints

- Stock Caddy, no plugins.
- The same in the systemd install and in compose, where `apexssl` shares Caddy's network namespace.
- A restart must not lose the reason, because people restart while fixing things.

## Choice

The Caddyfile sends those two loggers as JSON with `output net 127.0.0.1:8083`. `apexssl serve` listens there, matches each error to a domain by its hostname, and stores the last one on the domain: the reason in plain words, Caddy's message, and the time. The domain page shows it while the domain is `cert_failed`. ApexSSL's own certificate check still decides the state.

## Rejected alternatives

- **Tail a log file.** Needs a shared path, rotation handling and a volume in compose.
- **Read journald.** Only works for the systemd install.
- **Keep the reason in memory.** Gone after a restart.
- **A history per domain.** Nobody asked for more than the last error.

## Consequences

- One migration adds the last error to `domains`.
- Caddy's log fields are not a stable interface. An unrecognised error still shows Caddy's message, with the reason "Other".
- Until `apexssl` listens, Caddy retries the connection and keeps serving.

## Affected contracts

[Domain lifecycle, failure reason](../contracts/domain-lifecycle.md#failure-reason), [storage](../contracts/storage.md).
