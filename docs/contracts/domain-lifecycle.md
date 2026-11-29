# Domain lifecycle contract

This contract owns how a domain gets from "added" to "serving with a certificate", what the UI shows at each step, and when Caddy may issue a certificate. Ownership rules are decided in [0004](../decisions/0004-domain-ownership.md).

## States

| State | Meaning | Shown to the user as |
| --- | --- | --- |
| `pending_dns` | Added, DNS does not point at the instance yet | "Waiting for DNS" with the records to set |
| `misconfigured` | DNS answers, but with other addresses or extra records | "Invalid configuration" with what was found and what is expected |
| `pending_transfer` | Claimed by another project, waiting for the TXT record | "Verify ownership" with the TXT record |
| `issuing` | DNS is right, the first certificate is being issued | "Issuing certificate" |
| `active` | Certificate present, redirects served on https | A check, nothing else |
| `cert_failed` | Caddy reported an issuance error | "Certificate failed" with Caddy's reason |

Healthy is quiet: an `active` domain shows a check. Every other state is written in words.

## Expected records

The instance knows its public IPv4 and IPv6 (configured, or detected at start and confirmed by the admin). For a domain `example.com` with `include_www`:

| Name | Type | Value |
| --- | --- | --- |
| `example.com` | A | instance IPv4 |
| `example.com` | AAAA | instance IPv6, when configured; otherwise no AAAA record may exist |
| `www.example.com` | CNAME | `example.com`, or A/AAAA as above |
| `_apexssl.example.com` | TXT | `apexssl-verify=<token>`, only for a transfer |

## Checks

- The DNS check resolves through public resolvers (1.1.1.1 and 8.8.8.8 by default, configurable), never the host's resolver cache, and both resolvers must agree.
- A domain in `pending_dns`, `misconfigured` or `pending_transfer` is rechecked with backoff: every 30 s for the first 10 minutes after a change, every 5 minutes up to a day, then hourly. The UI's "Check now" runs one check at once.
- When the check passes, the domain moves to `issuing` and ApexSSL makes one https request to itself for the domain, so Caddy issues the certificate right away instead of on the first visitor.
- ApexSSL reads certificate state from Caddy's admin API on localhost and moves the domain to `active` or `cert_failed`.
- An `active` domain whose DNS stops pointing here is rechecked daily and shown as "Invalid configuration". It keeps its certificate until Caddy's renewal fails.

## The ask endpoint

`GET /internal/tls-allowed?domain=<name>` on the localhost listener answers 200 when `<name>` is a domain record (or its `www`) in state `issuing`, `active` or `cert_failed`, and 404 otherwise. It reads the in-memory snapshot, never SQLite.

## Removing a domain

Removing a domain deletes its rules and counters after a confirmation that names the domain. The audit log keeps the removal. Caddy stops renewing because the ask endpoint answers 404.
