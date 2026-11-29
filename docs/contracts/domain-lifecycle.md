# Domain lifecycle contract

This contract owns how a domain gets from "added" to "serving with a certificate", what the UI shows at each step, and when Caddy may issue a certificate. Ownership rules are decided in [0004](../decisions/0004-domain-ownership.md).

## States

| State | Meaning | Shown to the user as |
| --- | --- | --- |
| `pending_dns` | Added, DNS does not point at the instance yet | "Waiting for DNS" with the records to set |
| `misconfigured` | DNS answers, but with other addresses or extra records | "Invalid configuration" with what was found and what is expected |
| `pending_transfer` | Not a domain state: a `Transfer` record of the claiming project while the TXT record is missing. The domain keeps its state and keeps serving from the project that holds it | "Verify ownership" with the TXT record, shown to the claiming project |
| `issuing` | DNS is right, the first certificate is being issued | "Issuing certificate" |
| `active` | Certificate present, redirects served on https | A check, nothing else |
| `cert_failed` | The certificate check failed (see [Failure reason](#failure-reason)) | "Certificate failed" with Caddy's reason when it logged one, otherwise what the check found and a pointer to Caddy's log |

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
- A domain in `pending_dns`, `misconfigured` or `pending_transfer` is rechecked with backoff: every 30 s for the first 10 minutes after a change, every 5 minutes up to a day, then hourly. Due rechecks run up to 16 at a time, in no fixed order. The UI's "Check now" runs one check at once, at most once per 10 s per domain (429 otherwise). On an `issuing` domain it includes the certificate handshake and can take up to 180 s, so the UI shows the check as running instead of waiting on a spinner.
- When the check passes, the domain moves to `issuing` and ApexSSL makes one https request to itself for the domain, so Caddy issues the certificate right away instead of on the first visitor.
- ApexSSL reads certificate state with a TLS handshake against Caddy on localhost and moves the domain to `active` or `cert_failed`. Caddy's admin API cannot report it, see [Caddy integration](#caddy-integration).
- An `active` domain whose DNS stops pointing here is rechecked daily and shown as "Invalid configuration". It keeps its certificate until Caddy's renewal fails.

## The ask endpoint

`GET /internal/tls-allowed?domain=<name>` on the internal listener answers 200 when `<name>` is a domain record (or its `www` when `include_www` is set) in state `issuing`, `active` or `cert_failed`, and 404 otherwise. It reads the in-memory snapshot, never SQLite.

## Caddy integration

Pinned to Caddy v2.11.9 ([sources/manifest.json](../../sources/manifest.json)). Everything in this section was read from that release's docs and source, and the Caddyfile was run on that release on 2026-11-29 against a stand-in for `apexssl`, with Caddy's internal CA and test ports.

### Listeners

| Listener | Setting and default | Serves |
| --- | --- | --- |
| Admin | `APEXSSL_ADMIN_ADDR`, `127.0.0.1:8080` | The UI, `/api/v1` and `/health` |
| Redirect | `APEXSSL_REDIRECT_ADDR`, `127.0.0.1:8081` | Every redirect domain, chosen by the `Host` header |
| Internal | `APEXSSL_INTERNAL_ADDR`, `127.0.0.1:8082` | `/internal/tls-allowed` for Caddy's ask, never proxied |
| Caddy log | `APEXSSL_CADDY_LOG_ADDR`, `127.0.0.1:8083` | JSON lines of Caddy's `tls.obtain` and `tls.renew` loggers, see [Failure reason](#failure-reason). Plain TCP, no HTTP |

Caddy and `apexssl` share one network namespace (one host, or a compose setup where the service joins Caddy's network namespace), because the ask URL, the log output and the certificate check all use `127.0.0.1`. An install that changes a listener address edits the same address in the Caddyfile.

### Caddyfile

This is the file the release ships as `deploy/Caddyfile`.

```caddy
{
	on_demand_tls {
		permission http http://127.0.0.1:8082/internal/tls-allowed
	}

	# Certificate errors go to apexssl, which shows them on the domain page. soft_start
	# keeps Caddy running while apexssl is down; it retries and logs to stderr meanwhile.
	log apexssl {
		include tls.obtain tls.renew
		output net 127.0.0.1:8083 {
			soft_start
		}
		format json
	}

	# An include takes these loggers out of the default log, so this keeps them there too.
	log certificates {
		include tls.obtain tls.renew
	}
}

# Admin UI and API. Caddy manages this certificate from the start, not on demand.
{$APEXSSL_PUBLIC_URL} {
	reverse_proxy 127.0.0.1:8080
}

# Every other host is a redirect domain. The redirect listener closes the connection
# for hosts it does not know, and abort passes that on instead of answering 502.
(redirects) {
	@acme path /.well-known/acme-challenge/*
	respond @acme 404
	reverse_proxy 127.0.0.1:8081
	handle_errors {
		abort
	}
}

# http is answered in one hop, never upgraded to https first.
http:// {
	import redirects
}

# https gets its certificate on demand, once the ask endpoint says yes.
https:// {
	tls {
		on_demand
	}
	import redirects
}
```

What each part does, as observed on v2.11.9:

- **Admin host.** `APEXSSL_PUBLIC_URL` is the variable the service reads too ([0002](../decisions/0002-passkeys-and-invites.md)). It is an origin without a path or trailing slash, for example `https://redirects.example.com`. Caddy refuses to start when it is unset. Caddy gets this one certificate at start and answers the host's http requests with a 308 to https. The catch-all `http://` block does not swallow that redirect.
- **Ask.** `permission http <url>` is the current form of `ask <url>`. Both produce the same config, and the JSON field `ask` is marked for removal. Caddy sends `GET <url>?domain=<name>` with the SNI name of the handshake, follows no redirects and waits at most 10 s. A 2xx answer allows the certificate, anything else fails the handshake. Caddy asks when it has no certificate loaded for the name and again before it renews one. A client without SNI makes Caddy ask for the local IP address, which gets a 404.
- **Internal listener.** The ask endpoint has its own listener that Caddy never proxies to, so it is unreachable from outside without a path filter.
- **Host.** `reverse_proxy` passes `Host` unchanged, including a port the client sent, and adds `X-Forwarded-For`, `X-Forwarded-Proto` and `X-Forwarded-Host`. Responses gain a `Via: 1.0 Caddy` header.
- **Unknown hosts.** Over https Caddy fails the handshake with TLS alert 80 (internal error) because the ask said no, before any request is read. Over http, or over https with a known SNI name and another `Host`, the request reaches the redirect listener, which closes the connection. `reverse_proxy` then fails and `handle_errors { abort }` closes the client connection without a response. The same happens for every host while `apexssl` is down.
- **Certificate errors.** The two `log` blocks send `tls.obtain` and `tls.renew` to the Caddy log listener and keep them in Caddy's own log, see [Failure reason](#failure-reason).
- **ACME challenges.** Caddy answers the HTTP-01 challenges it started itself before any site block runs. Other requests below `/.well-known/acme-challenge/` would be proxied, so the `@acme` block answers them with 404 and none reaches the engine.

### Certificate state

The admin API of v2.11.9 has no endpoint that reports certificates or issuance errors per domain. Its routes are `/config/`, `/id/`, `/load`, `/adapt`, `/stop`, `/metrics`, `/pki/ca/<id>`, `/pki/ca/<id>/certificates` and `/reverse_proxy/upstreams`. `/pki` covers only Caddy's own internal CA, and `/metrics` has no certificate series. ApexSSL reads certificate state with a TLS handshake instead:

1. Connect to `APEXSSL_CADDY_TLS_ADDR` (default `127.0.0.1:443`) with the domain name as SNI.
2. Skip chain verification and read the leaf certificate. Caddy never presents a certificate for a name it holds none for, and skipping the chain lets the same check work with Caddy's internal CA in tests.
3. The name passes when the handshake completes, the leaf's subject alternative names contain the name, and the current time is inside its validity period. ApexSSL stores the leaf's `notAfter` and issuer.

A domain record with `include_www` is checked for both names and passes when both pass. The stored expiry is the earlier of the two.

| When | What happens |
| --- | --- |
| The domain turns `issuing` | One check at once. This handshake is the self-request of the Checks section: Caddy holds it while it obtains the certificate, for up to 180 s, so the check waits that long. |
| Every name passes | The domain turns `active`. |
| Caddy fails a handshake, or presents a certificate that does not pass | The domain turns `cert_failed`. |
| The TCP connection is refused or times out | Caddy is not running. The state stays as it is and the check runs again after 30 s. |
| The domain is `cert_failed` | One check per hour, and one on "Check now". Each check can make Caddy try the CA again, and Let's Encrypt allows 5 failed validations per hostname per hour. |
| The domain is `active` | One check per day together with the daily DNS recheck. It refreshes the stored expiry, and a failed check turns the domain `cert_failed`. |

### Failure reason

A failed handshake carries no reason. The ACME error (a CAA record, a rate limit, a failed challenge) is only in Caddy's log, so the Caddyfile sends Caddy's `tls.obtain` and `tls.renew` loggers as JSON lines to the Caddy log listener ([0009](../decisions/0009-caddy-certificate-errors.md)). ApexSSL's own check still decides the state and stores what it found:

| Code | Meaning |
| --- | --- |
| `handshake_failed` | Caddy ended the handshake with an alert. Issuance failed or is still failing |
| `handshake_timeout` | No certificate after 180 s |
| `name_mismatch` | The certificate does not cover the name |
| `expired` | The certificate is outside its validity period |

Next to it, the domain keeps the last error Caddy logged: a reason, Caddy's message and the time it arrived. The domain page shows it while the domain is `cert_failed`, with the message as Caddy wrote it. Turning `active` clears it.

An entry counts when its level is `error`, its logger is `tls.obtain` or `tls.renew`, and it has an `identifier` and an `error`. On v2.11.9 that is the line "could not get certificate from issuer", one per issuer and attempt. `error` holds the ACME problem as `HTTP <status> <type> - <detail>`, for example:

```json
{"level":"error","ts":1795945139.006588,"logger":"tls.obtain","msg":"could not get certificate from issuer","identifier":"caa.test","issuer":"127.0.0.1:14000-dir","error":"HTTP 403 urn:ietf:params:acme:error:caa - CAA record for caa.test prevents issuance"}
```

The `identifier` is matched to the domain of that name or, for `www.<name>`, to the domain with `include_www`. Entries for other names are ignored. The reason comes from the first problem type in `error` that maps to one, so a `compound` problem counts by its subproblems:

| Reason | ACME problem types | Shown as |
| --- | --- | --- |
| `caa` | `caa` | A CAA record forbids the certificate authority to issue |
| `rate_limited` | `rateLimited` | The certificate authority's rate limit was hit |
| `challenge_failed` | `dns`, `connection`, `tls`, `incorrectResponse` | The certificate authority could not look up or reach the domain |
| `unauthorized` | `unauthorized` | The challenge reached a server that did not answer it |
| `other` | any other type, or a message without one | Other, with Caddy's message |

What was observed on v2.11.9, with a stand-in ACME server that refused each name with one problem type (the lines are kept in `fixtures/caddy/obtain-errors.jsonl`):

- The ACME client logs as `http.acme_client` and the issuer as `http`, not under `tls.issuance.acme`. Only `tls.obtain` carries every failure, including a rate limit on the new order, which never reaches a challenge. Renewals log the same line under `tls.renew` (certmagic v0.25.6 source).
- A `log` block with `include` removes those loggers from Caddy's default log. The `certificates` block puts them back on stderr, so `journalctl -u caddy` still shows them.
- Caddy holds the on-demand handshake while it retries a refused certificate a minute later, so the check ends with `handshake_timeout` after 180 s. The reason arrives within a second of the refusal.
- Without `soft_start` Caddy refuses to start while nothing listens on the address. With it, Caddy starts, keeps serving, and writes the entries to stderr until it can connect. It dials again on a write at most every 10 s, so an error logged in the 10 s after a failed dial reaches only Caddy's own log; Caddy's next attempt, a minute or more later, arrives.
- Caddy's log fields are not a stable interface. An entry whose fields change is ignored, and an unknown problem type shows as Other with Caddy's message.

### Admin API use

`apexssl serve` makes no admin API call. `apexssl check` makes one to confirm that Caddy runs this Caddyfile and asks this instance:

```
GET http://127.0.0.1:2019/config/apps/tls/automation/on_demand
200 {"permission":{"endpoint":"http://127.0.0.1:8082/internal/tls-allowed","module":"http"}}
```

## Removing a domain

Removing a domain deletes its rules and counters after a confirmation that names the domain. The audit log keeps the removal. Caddy stops renewing because the ask endpoint answers 404.
