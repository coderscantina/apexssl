# Rule fixtures

Hand-written domain and rule sets with the expected answer for the [redirect rules contract](../../docs/contracts/redirect-rules.md). Every expected `location` was worked out from the contract, not from code. If an engine disagrees with a case, check the contract first and don't edit the case to match the engine.

## Format

Each `*.json` file is independent. Load its domains into one snapshot, then run its cases against that snapshot.

```json
{
  "domains": [
    {
      "name": "shop.example",
      "include_www": true,
      "default_target": "https://target.example/",
      "default_status": 301,
      "default_keep_path": false,
      "default_keep_query": false,
      "rules": [
        { "kind": "exact", "source": "/a", "target": "https://target.example/b", "status": 301, "keep_query": false, "position": 0, "enabled": true }
      ]
    }
  ],
  "cases": [
    { "url": "https://shop.example/a", "status": 301, "location": "https://target.example/b", "note": "which contract rule this proves" }
  ]
}
```

- `domains` and `rules` use the field names of the contract's domain record and rule record. Every field is present. Rule sources are already stored normalized. `position` only orders regex rules and is `0` on exact and prefix rules. The order of the `rules` array has no meaning.
- `cases[].url` is the full request URL. Split it into scheme, host (with port, if given), path and query without normalizing or re-encoding anything. The host keeps its case. Many URL libraries lowercase hosts and rewrite paths, so check what the one you use changes.
- `cases[].method` is optional and defaults to `GET`.
- `cases[].location` is the exact `Location` value, compared byte for byte.
- A `location` of `null` means the listener closes the connection without a response. `status` is then `444`, nginx's code for this. No client receives it.
- `cases[].note` names the contract rule the case proves. "Normalization 2" is item 2 of the Normalization list, "Precedence 3" item 3 of the Precedence list. Other notes name the contract section.
- `refused` is optional and only used by `self-redirect.json`. Each entry has `domain` (a `name` from the same file), `change` and `note`. Saving `change` on that domain must fail. `change` holds either domain fields to overwrite or a `rules` list of rules to add. These test save-time validation, not request matching.

## Files

| File | Covers |
| --- | --- |
| `precedence.json` | Exact, prefix, regex, default, longest prefix, regex position order, disabled rules |
| `normalization.json` | Percent-decoding, trailing slashes, case, host lowercasing and port, http, `www`, punycode |
| `prefix.json` | Remainders, `/blog` itself, targets with and without `/*`, the `/*` catch-all |
| `regex.json` | `$1` to `$9`, `${name}`, whole-path matching |
| `query.json` | `keep_query` per rule kind, targets with and without a query, `default_keep_path` |
| `self-redirect.json` | Targets on the same domain record: allowed ones and ones refused at save time |
| `unknown-host.json` | Unknown hosts, `include_www` off, other methods |

## Not covered by cases

- `HEAD` returning headers only: the case checks status and `Location`. The listener test must also check for an empty body.
- `/.well-known/acme-challenge/*` never reaching the engine: this is Caddy routing, so it needs a test against the Caddyfile.
- The contract's Hits section: counters are not part of this format.

## Where the contract is silent

No case depends on these. Add cases once the contract settles them.

- A request with an empty query (`/a?`).
- Merged slashes inside a path (`//a//b`) and dot segments (`/a/../b`).
- The hex case of percent sequences that stay encoded (`%c3%bc` and `%C3%BC`), and how a non-ASCII exact source such as `/düsseldorf` is stored.
- A `keep_query` target that ends in a bare `?`.
- A regex capture group that did not take part in the match, and a `$1` directly followed by letters or digits.
- Captures in the host part of a target.
- `default_keep_path` on a `default_target` that holds a query.
- Whether a prefix, regex or disabled rule can be refused as a self-redirect.

Two readings the cases rely on:

- When `/blog/*` matches `/blog`, the remainder is empty, so a `https://target.example/news/*` target gives `https://target.example/news/`.
- The appended query is the request's query string as received.
