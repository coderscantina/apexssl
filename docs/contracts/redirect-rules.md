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

1. Percent-decode unreserved characters only, keep the rest encoded.
2. Remove trailing slashes, except for the root `/`. `/foo/` and `/foo` match the same rule (the nginx `map $uri $stq_path` behavior on ops02).
3. Matching is case-sensitive, like nginx. Exact sources are stored normalized.

## Precedence

1. **Exact**: one hashmap lookup on the normalized path.
2. **Prefix**: the longest matching prefix wins. A prefix `/blog/*` matches `/blog` and everything below it.
3. **Regex**: rules in `position` order, first match wins. Compiled into one `RegexSet` per domain to find candidates, then the first matching rule's pattern resolves captures.
4. **Default**: the domain's default target.

## Building the Location

- Exact and regex: the target, with captures substituted for regex.
- Prefix with a `/*` target: the target without `*`, plus the remainder after the matched prefix.
- Default with `keep_path`: `default_target` without its trailing slash, plus the normalized path.
- When `keep_query` is set and the request has a query, append `?query`, or `&query` when the target already holds one.
- The result is always one absolute URL. ApexSSL never redirects to itself in a loop: a target whose host resolves to the same domain record and the same path is refused at save time.

## Unknown hosts and other methods

- A host that is no domain record: the redirect listener closes the connection without a response (Caddy is configured to do the same before proxying when the ask endpoint said no).
- Every method gets the redirect. `HEAD` gets headers only.
- `/.well-known/acme-challenge/*` is Caddy's and never reaches the engine.

## Hits

Every answered request increments the counter of the rule that matched, or the domain's default counter. A default answer for a path not equal to `/` also increments the domain's unmatched-path counter for that normalized path. See [0006](../decisions/0006-stats-and-audit.md).

## ops02 fixture

Milestone 01 captures `fixtures/ops02/`: the nginx config from `/etc/nginx/conf.d/redirects` and a `expectations.csv` of request URL, expected status and `Location`, generated with curl against the live host. It covers every domain, apex and `www`, http and https, every map entry, a trailing slash variant, a query string variant and an unknown path. The engine, the importer and the cutover in milestone 05 all test against it.
