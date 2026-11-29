# Redirect rules contract

This contract owns how a request becomes a redirect. The engine (`crates/engine`) implements it, the UI's URL tester shows it, and the importer must produce rules that behave the same.

## Inputs

A request has a host, a scheme, a path and an optional query string. The host is lowercased and its port dropped. `www.<domain>` and `<domain>` belong to the same domain record when the domain has `include_www` set (the default).

## Domain record

| Field | Meaning |
| --- | --- |
| `name` | The apex or host, lowercased, IDN stored as punycode |
| `include_www` | Also answer for `www.<name>` |
| `default_target` | Absolute URL used when no rule matches |
| `default_status` | 301, 302, 307 or 308 |
| `default_keep_path` | Append the request path to `default_target` |
| `default_keep_query` | Append the request query to the result |

## Rule record

| Field | Meaning |
| --- | --- |
| `kind` | `exact`, `prefix` or `regex` |
| `source` | Exact: a path. Prefix: a path ending in `/*`. Regex: a pattern matched against the whole normalized path |
| `target` | Absolute URL. Prefix rules may end in `/*` to append the remainder. Regex targets may use `$1` to `$9` and `${name}` |
| `status` | 301, 302, 307 or 308 |
| `keep_query` | Append the request query to the result |
| `position` | Order among regex rules of one domain |
| `enabled` | Disabled rules are stored and shown, never matched |

## Normalization

Matching uses a normalized copy of the path, the same way nginx matches `$uri` in a `map`. Building the Location uses the request as received (see below).

1. Percent-decode the whole path, `%2F` included, as UTF-8. A path with an invalid escape is matched as received, undecoded.
2. Merge repeated slashes and resolve `.` and `..` segments, never above the root.
3. Remove trailing slashes, except for the root `/`. `/foo/` and `/foo` match the same rule.
4. Exact and prefix matching ignore ASCII case (`/Schlafexperte/WIEN` matches `/schlafexperte/wien`). Letters outside ASCII compare as they are. Regex rules match the normalized path with its case kept; a pattern can opt in with `(?i)`.
5. Sources are stored as entered and normalized with steps 1 to 3 at save time, so `/d%C3%BCsseldorf` and `/düsseldorf` are the same source. Two sources that normalize to the same key on one domain are refused at save time.

## Precedence

1. **Exact**: one hashmap lookup on the normalized, case-folded path.
2. **Prefix**: the longest matching prefix wins. A prefix `/blog/*` matches `/blog` and everything below it.
3. **Regex**: rules in `position` order, first match wins. One multi-pattern set per domain finds the candidates, then the first matching rule's own pattern resolves captures. A domain whose enabled regex rules do not compile together is refused at save time (`regex_set_too_large`) and skipped with an error log at startup.
4. **Default**: the domain's default target.

## Building the Location

- Exact: the target.
- Regex: the target with `$1` to `$9`, `${n}` and `${name}` replaced by the captures. `$1` is one digit, so `$10` is `$1` followed by `0`; use `${10}` for more. A group that did not take part in the match is empty. Captures are percent-encoded for a URL path (`/` kept) before they are inserted. Captures may only appear after the target's host; a target with a capture in the scheme or host is refused at save time.
- Prefix with a `/*` target: the target without `*`, plus the remainder after the matched prefix, taken from the normalized path and percent-encoded. When `/blog/*` matches `/blog`, the remainder is empty, so `https://t.example/news/*` gives `https://t.example/news/`.
- Default with `keep_path`: `default_target` without its trailing slash, plus the request path exactly as received (encoding, case and trailing slash unchanged). A default target that holds a query cannot use `keep_path`; that combination is refused at save time.
- When `keep_query` is set and the request has a non-empty query, append `?query` as received, or `&query` when the target already holds one. An empty query (`/a?`) counts as no query.
- A target that ends in a bare `?` is saved without it.
- The result is always one absolute URL. ApexSSL never redirects to itself in a loop: an exact rule or a default whose target is the same domain record and the same normalized path is refused at save time. Prefix and regex targets are not checked.

## Unknown hosts and other methods

- A host that is no domain record: the redirect listener closes the connection without a response (Caddy is configured to do the same before proxying when the ask endpoint said no).
- Every method gets the redirect. `HEAD` gets headers only.
- `/.well-known/acme-challenge/*` is Caddy's and never reaches the engine.

## Hits

Every answered request increments the counter of the rule that matched, or the domain's default counter. A default answer for a path not equal to `/` also increments the domain's unmatched-path counter for that normalized path. See [0006](../decisions/0006-stats-and-audit.md).

## ops02 fixture

`fixtures/ops02/` holds the nginx config of `/etc/nginx/conf.d/redirects` and `expectations.csv` (request URL, status, `Location`), captured with curl against the live host on 2026-11-29. It covers every domain, apex and `www`, http and https, every map entry, trailing slash and query variants, and an unknown path. The engine, the importer and the cutover in milestone 05 test against it.

The test compares the final destination: when ops02 answers with a redirect to another of its own domains (http to https on the same host), follow it and compare the last `Location`. These differences from ops02 are intended and the test lists them as such:

- One hop: `http://coderscantina.com/x` goes straight to `https://www.coderscantina.com/x` instead of via `https://coderscantina.com/x` (and the same for ravnmail.com, rockhouse.at, schmidtauto.at).
- No bare `?`: fahrzeuge.motormobil.at without a query redirects to `.../lagernde-fahrzeuge/`, not `.../lagernde-fahrzeuge/?`.
- No extra response headers: ops02 adds `X-Frame-Options`, `X-Content-Type-Options` and `X-XSS-Protection` on some vhosts; a redirect has no content for them to protect.
- An unknown host over https fails the TLS handshake (Caddy has no certificate for it) instead of redirecting to www.coderscantina.com.
