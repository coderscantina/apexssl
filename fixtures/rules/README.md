# Rule fixtures

Hand-written domain and rule sets with the expected answer for the [redirect rules contract](../../docs/contracts/redirect-rules.md). Every expected `location` was worked out from the contract, not from code. If an engine disagrees with a case, check the contract first and don't edit the case to match the engine.

## Format

Each `*.json` file is independent. Save its domains the way the API does (the save-time cleanup, then validation, which must pass), load them into one snapshot, then run its cases against that snapshot.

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

- `domains` and `rules` use the field names of the contract's domain record and rule record. Every field is present. Sources and targets are written as an operator would enter them: sources are not pre-normalized, and a target may end in a bare `?` that the save-time cleanup removes. `position` only orders regex rules and is `0` on exact and prefix rules. The order of the `rules` array has no meaning.
- `cases[].url` is the full request URL. Split it into scheme, host (with port, if given), path and query without normalizing or re-encoding anything. The host keeps its case. Many URL libraries lowercase hosts and rewrite paths, so check what the one you use changes.
- `cases[].method` is optional and defaults to `GET`.
- `cases[].location` is the exact `Location` value, compared byte for byte.
- A `location` of `null` means the listener closes the connection without a response. `status` is then `444`, nginx's code for this. No client receives it.
- `cases[].note` names the contract rule the case proves. "Normalization 2" is item 2 of the Normalization list, "Precedence 3" item 3 of the Precedence list. Other notes name the contract section.
- `refused` is optional. Each entry has `domain` (a `name` from the same file), `change`, `code`, `field` and `note`. Saving `change` on that domain must fail with an error that has this `code` and `field`. `change` holds either domain fields to overwrite or a `rules` list of rules to append after the domain's own rules, so `rules[<n>]` counts from the domain's rules. These test save-time validation, not request matching.
- `code` is the engine's validation code. `rule_exists` is the API error of the same name, every other code answers as the API's `validation`.

## Files

| File | Covers |
| --- | --- |
| `precedence.json` | Exact, prefix, regex, default, longest prefix, regex position order, disabled rules, precedence after normalization |
| `normalization.json` | Percent-decoding with `%2F`, invalid escapes, merged slashes, dot segments, trailing slashes, ASCII case folding, `(?i)`, non-ASCII sources, host lowercasing and port, http, `www`, punycode, duplicate normalized sources |
| `prefix.json` | Remainders and their encoding, `/blog` itself, targets with and without `/*`, the `/*` catch-all, case folding, duplicate prefixes |
| `regex.json` | `$1` to `$9`, `${name}`, `${n}`, `$10`, unused groups, capture encoding, whole-path matching |
| `query.json` | `keep_query` per rule kind, targets with and without a query, empty queries, bare `?` cleanup, `default_keep_path` with the received path |
| `self-redirect.json` | Targets on the same domain record: allowed ones and ones refused at save time |
| `validation.json` | Save-time refusals: captures in scheme or host, `keep_path` with a query, invalid and too long regexes, lengths, status codes, targets, sources, duplicates |
| `unknown-host.json` | Unknown hosts, `include_www` off, other methods |

## Not covered by cases

- `HEAD` returning headers only: the case checks status and `Location`. The listener test must also check for an empty body.
- `/.well-known/acme-challenge/*` never reaching the engine: this is Caddy routing, so it needs a test against the Caddyfile.
- The contract's Hits section: counters are not part of this format.

## Where the contract is silent

No case depends on these.

- A percent escape that decodes to bytes that are not UTF-8 (`%FF`). The engine treats it like an invalid escape.
- Whether a path with an invalid escape still gets steps 2 and 3 (merged slashes, dot segments, trailing slashes). The engine applies them to the undecoded path.
- `$0`, and a `${name}` that names no group of the pattern. The engine inserts the whole match for `$0` and nothing for an unknown name.
- A host with a trailing dot (`example.com.`).

Readings the cases rely on:

- Percent-encoding a remainder or a capture keeps the unreserved bytes (`A-Z a-z 0-9 - . _ ~`) and `/`, encodes every other byte, and writes uppercase hex.
- A self-redirect check compares hosts lowercased and without port, and target paths normalized and case-folded like a request. A disabled exact rule is checked too, since the contract makes no exception for it.
- A default without `keep_path` loops when its own target path reaches the default, so it is refused unless an enabled rule answers that path. A `keep_path` default on its own record with an empty path loops for every path and is always refused.
- When `/blog/*` matches `/blog`, the remainder is empty, so a `https://target.example/news/*` target gives `https://target.example/news/`.
