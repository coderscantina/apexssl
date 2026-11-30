# API contract

This contract owns the JSON API under `/api/v1`: every resource of the first release, the role each call needs, its request and response shapes and its error codes. The UI and API tokens use the same calls. The shape of the API is decided in [0005](../decisions/0005-rest-api-and-generated-types.md), who may call what in the [access contract](access.md), and the tables behind it in the [storage contract](storage.md).

The types below seed `crates/protocol`. Once that crate exists, its generated OpenAPI file is the published schema, and this document stays the place where a route, its role and its errors are agreed.

## Conventions

- The API lives on the admin host under `/api/v1`. Bodies are JSON in UTF-8, except the CSV import and export of rules.
- Ids are UUIDs, written as lowercase hyphenated strings.
- Fields ending in `_at` are Unix times in milliseconds. Days are `YYYY-MM-DD` strings in UTC.
- A request body with an unknown field is refused with `validation`. A `PATCH` changes only the fields it names.
- 200 answers with a body, 201 with the created resource, 204 without a body.
- Types are written in TypeScript notation. `T | null` fields are always present.

## Authentication

| Principal | Sent as | Notes |
| --- | --- | --- |
| User | Cookie `apexssl_session` (HttpOnly, Secure, SameSite=Lax, Path `/`, 30 days) | Set by the three `finish` calls, cleared by `DELETE /api/v1/session` |
| API token | `Authorization: Bearer apx_<secret>` | A request with this header ignores the cookie |

Every request that is not `GET` or `HEAD` and carries no bearer token needs an `Origin` header equal to the origin of `APEXSSL_PUBLIC_URL` and the header `x-apexssl-request: 1`. Without them it is refused with 403 `bad_origin`, before anything else is checked.

The Role column of the resource tables uses these values:

| Role | Meaning |
| --- | --- |
| none | No authentication |
| any | Any user or API token |
| user | A signed-in user. API tokens get 403 `forbidden` |
| viewer, editor, manager, owner | At least this role in the project of the path, or of the domain in the path. An admin counts as owner everywhere |
| admin | Instance admin. API tokens get 403 `forbidden` |

Checks run in this order, and the first failure answers:

1. Authentication: 401 `unauthenticated`.
2. Visibility of the project or domain in the path: 404 `not_found`.
3. Role: 403 `forbidden`.
4. The body: 400 `bad_request`, 422 `validation`.
5. The state of the resource: 404 `not_found` for a missing child such as a rule, then 409 and 410.

## Errors

Every error answers with this body:

```ts
type ErrorBody = {
  error: {
    code: string
    message: string
    /** The request field at fault, for example "target" or "rules[12].source". */
    field?: string
    /** Only with `forbidden` from a role check: "viewer" | "editor" | "manager" | "owner" | "admin". */
    required_role?: string
  }
}
```

`required_role` is an addition to the shape in 0005, because the access contract asks for the required role on a 403.

| Status | Code | When |
| --- | --- | --- |
| 400 | `bad_request` | Malformed JSON or CSV, wrong content type, bad query parameter, bad cursor |
| 400 | `passkey_failed` | A passkey ceremony could not be verified, or its challenge is unknown, used or older than 5 minutes |
| 401 | `unauthenticated` | No session or token, or it is expired or revoked |
| 403 | `forbidden` | Visible, but the role is too low. Also a token on a user-only or admin call |
| 403 | `bad_origin` | A write without the `Origin` and marker header |
| 404 | `not_found` | The resource does not exist or is not visible to the principal |
| 409 | `email_taken` | Another user has this email |
| 409 | `already_member` | The user accepting an invite already has a role in the project, or is already an admin |
| 409 | `last_owner` | The change would leave a project without an owner |
| 409 | `last_admin` | The change would leave the instance without an admin |
| 409 | `last_passkey` | The user's last passkey cannot be removed |
| 409 | `domain_exists` | The project already holds this domain or already claims it |
| 409 | `domain_conflict` | The name overlaps another record through `www`, for example `www.example.com` while `example.com` includes its `www` |
| 409 | `rule_exists` | The domain already has a rule with this kind and source |
| 410 | `link_used` | The invite or recovery link was used |
| 410 | `link_revoked` | The invite was revoked |
| 410 | `link_expired` | The invite or recovery link expired |
| 413 | `too_large` | The body or a list is over a limit |
| 422 | `validation` | A field is invalid. `field` names it |
| 429 | `rate_limited` | "Check now" was called twice for one domain or transfer within 10 seconds |
| 500 | `internal` | Anything else |

## Pagination

Every list answers with a page:

```ts
type Page<T> = { items: T[]; next_cursor: string | null }
```

Lists marked "paged" take `limit` (default 100, at most 1,000) and `cursor`, the `next_cursor` of the page before. A cursor is opaque and only valid with the same other query parameters. All other lists return everything with `next_cursor: null`, so they can become paged later without a new API version.

Every paged list sorts by a key that ends in the row id, and a cursor holds the key of the last row of its page and the name of the sort. The next page starts after that key, not at a count of rows, so rows added, removed or reordered between two calls don't shift the boundary: a rule list sorted by `hits` shows no rule twice while counts grow. A rule whose hits carry it from the unread part of the list into the read part between two calls is not shown in that walk. A cursor that is malformed or was made for another list or `sort` answers 400 `bad_request`.

| List | Sorted by |
|---|---|
| Domains | Needing attention first, then name |
| Rules, `sort=order` | Kind (exact, prefix, regex), position, source |
| Rules, `sort=hits` | Hits in the range, most first, then kind and source |
| Unmatched paths | Hits in the range, most first, then path |
| Audit log | Newest first |
| Admin users, admin projects | Id, which is creation order |

## Limits

| What | Limit |
| --- | --- |
| Request body | 1 MiB, and 32 MiB for `PUT /api/v1/domains/{domain_id}/rules` |
| Rules per domain | 100,000 |
| `source`, `target`, `default_target` | 2,048 bytes |
| Regex `source` | 1,024 bytes, and it must compile |
| Names of projects, users, passkeys and tokens | 1 to 64 characters |
| Email | 254 characters |
| Date range of a stats call | 400 days |

## Session and sign-in

A passkey ceremony is two calls. `start` answers with the WebAuthn options, `finish` takes the browser's credential.

```ts
/** `options` is the JSON `webauthn-rs` produces: `{ publicKey: ... }` for navigator.credentials.get or create. */
type Ceremony = { challenge_id: string; options: object }
/** `credential` is the browser's PublicKeyCredential as JSON. */
type CeremonyFinish = { challenge_id: string; credential: object }

type Me = { kind: 'user' | 'token'; user: Account | null; token: Token | null }
type Account = {
  id: string
  email: string
  name: string
  is_admin: boolean
  theme: 'system' | 'light' | 'dark'
  accent: 'fuchsia' | 'mint'
}
type Session = {
  id: string
  /** Name of the passkey that opened the session. */
  passkey_name: string
  created_at: number
  last_seen_at: number
  expires_at: number
  current: boolean
}
type Passkey = { id: string; name: string; created_at: number; last_used_at: number | null }
```

| Method | Path | Role | Request | Response |
| --- | --- | --- | --- | --- |
| `POST` | `/api/v1/session/start` | none | none | 200 `Ceremony` |
| `POST` | `/api/v1/session/finish` | none | `CeremonyFinish` | 200 `Me`, sets the cookie |
| `GET` | `/api/v1/session` | any | | 200 `Me` |
| `DELETE` | `/api/v1/session` | user | | 204, clears the cookie |
| `GET` | `/api/v1/sessions` | user | | 200 `Page<Session>`, the caller's own |
| `DELETE` | `/api/v1/sessions/{session_id}` | user | | 204 |
| `PATCH` | `/api/v1/account` | user | `{ name?, theme?, accent? }` | 200 `Account` |
| `GET` | `/api/v1/passkeys` | user | | 200 `Page<Passkey>`, the caller's own |
| `POST` | `/api/v1/passkeys/start` | user | none | 200 `Ceremony` |
| `POST` | `/api/v1/passkeys/finish` | user | `CeremonyFinish & { name: string }` | 201 `Passkey` |
| `PATCH` | `/api/v1/passkeys/{passkey_id}` | user | `{ name: string }` | 200 `Passkey` |
| `DELETE` | `/api/v1/passkeys/{passkey_id}` | user | | 204, or 409 `last_passkey` |

- Sign-in is usernameless: the browser offers the passkeys it holds for the admin host.
- Removing a passkey ends the sessions it opened.
- A session lasts 30 days from sign-in. No IP address or user agent is stored for it.

## Invites and recovery

```ts
type Invite = {
  id: string
  /** null for an instance admin invite. */
  project_id: string | null
  role: 'owner' | 'manager' | 'editor' | 'viewer' | 'admin'
  /** A note on who the link is for. Nothing is sent to it. */
  email: string | null
  /** Name of the inviting user, null when the link came from `apexssl invite`. */
  created_by: string | null
  created_at: number
  expires_at: number
}
type InviteCreated = { invite: Invite; url: string }
type InvitePreview = {
  role: Invite['role']
  project_name: string | null
  invited_by: string | null
  email: string | null
  expires_at: number
}
type LinkCreated = { url: string; expires_at: number }
```

| Method | Path | Role | Request | Response |
| --- | --- | --- | --- | --- |
| `GET` | `/api/v1/projects/{project_id}/invites` | owner | | 200 `Page<Invite>`, pending ones |
| `POST` | `/api/v1/projects/{project_id}/invites` | owner | `{ role: 'owner' \| 'manager' \| 'editor' \| 'viewer', email?: string }` | 201 `InviteCreated` |
| `DELETE` | `/api/v1/projects/{project_id}/invites/{invite_id}` | owner | | 204 |
| `GET` | `/api/v1/admin/invites` | admin | | 200 `Page<Invite>`, pending admin invites |
| `POST` | `/api/v1/admin/invites` | admin | `{ email?: string }` | 201 `InviteCreated` |
| `DELETE` | `/api/v1/admin/invites/{invite_id}` | admin | | 204 |
| `POST` | `/api/v1/invites/lookup` | none | `{ token: string }` | 200 `InvitePreview` |
| `POST` | `/api/v1/invites/start` | none | `{ token: string, email: string, name: string }` | 200 `Ceremony` |
| `POST` | `/api/v1/invites/finish` | none | `CeremonyFinish & { passkey_name: string }` | 201 `Me`, sets the cookie |
| `POST` | `/api/v1/invites/accept` | user | `{ token: string }` | 200 `{ project_id: string \| null }` |
| `POST` | `/api/v1/admin/users/{user_id}/recovery-link` | admin | none | 201 `LinkCreated` |
| `POST` | `/api/v1/recovery/lookup` | none | `{ token: string }` | 200 `{ email: string, name: string, expires_at: number }` |
| `POST` | `/api/v1/recovery/start` | none | `{ token: string }` | 200 `Ceremony` |
| `POST` | `/api/v1/recovery/finish` | none | `CeremonyFinish & { passkey_name: string }` | 201 `Me`, sets the cookie |

- Links are `<APEXSSL_PUBLIC_URL>/invite#<token>` and `<APEXSSL_PUBLIC_URL>/recover#<token>`. The token is in the fragment, so it reaches the server only in a request body and never in a log line. `url` is answered once, the server keeps a digest.
- A new user goes through `lookup`, `start` and `finish`: `finish` creates the user, the passkey, the membership or admin flag and a session, and marks the invite used. A signed-in user calls `accept` instead.
- A link is used up by `finish` or `accept`, not by `lookup` or `start`. An unknown token answers 404 `not_found`, a known one that no longer works answers 410.
- `invites/start` answers 409 `email_taken` when the email belongs to an existing user. That person signs in and accepts instead.
- A new recovery link replaces the user's earlier unused one. Recovery adds a passkey and opens a session. It removes no passkey and ends no session.

## Projects, members and tokens

```ts
type Role = 'owner' | 'manager' | 'editor' | 'viewer'
type Project = {
  id: string
  name: string
  /** The caller's role here. An admin without a membership sees "owner". */
  role: Role
  domain_count: number
  created_at: number
}
type Member = {
  user_id: string
  email: string
  name: string
  role: Role
  joined_at: number
  last_seen_at: number | null
  passkey_count: number
}
type Token = {
  id: string
  project_id: string
  name: string
  role: 'editor' | 'viewer'
  /** The first 12 characters of the secret, to tell tokens apart. */
  prefix: string
  /** Name of the creating user, null once that user is removed. */
  created_by: string | null
  created_at: number
  last_used_at: number | null
}
```

| Method | Path | Role | Request | Response |
| --- | --- | --- | --- | --- |
| `GET` | `/api/v1/projects` | any | | 200 `Page<Project>`: the caller's projects, all for an admin, one for a token |
| `POST` | `/api/v1/projects` | admin | `{ name: string }` | 201 `Project` |
| `GET` | `/api/v1/projects/{project_id}` | viewer | | 200 `Project` |
| `PATCH` | `/api/v1/projects/{project_id}` | owner | `{ name: string }` | 200 `Project` |
| `DELETE` | `/api/v1/projects/{project_id}` | owner | | 204 |
| `GET` | `/api/v1/projects/{project_id}/members` | owner | | 200 `Page<Member>` |
| `PATCH` | `/api/v1/projects/{project_id}/members/{user_id}` | owner | `{ role: Role }` | 200 `Member`, or 409 `last_owner` |
| `DELETE` | `/api/v1/projects/{project_id}/members/{user_id}` | owner | | 204, or 409 `last_owner` |
| `GET` | `/api/v1/projects/{project_id}/tokens` | owner | | 200 `Page<Token>` |
| `POST` | `/api/v1/projects/{project_id}/tokens` | owner | `{ name: string, role: 'editor' \| 'viewer' }` | 201 `{ token: Token, secret: string }` |
| `DELETE` | `/api/v1/projects/{project_id}/tokens/{token_id}` | owner | | 204 |

- A new project has no members. The admin who created it acts as owner and invites the first owner.
- Deleting a project removes its domains, rules, counters, tokens, invites and audit log. One entry in the instance audit log keeps the project name and its domain names.
- `secret` is `apx_` followed by 43 base64url characters. It is answered once, the server keeps a digest.
- Revoking a token deletes it. The audit log keeps its name.
- Members join through invites only. There is no call that adds a user to a project directly.

## Domains

```ts
type DomainState = 'pending_dns' | 'misconfigured' | 'issuing' | 'active' | 'cert_failed'
type DomainSummary = {
  id: string
  project_id: string
  project_name: string
  name: string
  include_www: boolean
  state: DomainState
  /** false while the last DNS check did not pass. An active domain with false is shown as "Invalid configuration". */
  dns_ok: boolean
  default_target: string
  default_status: 301 | 302 | 307 | 308
  rule_count: number
  /** Hits today so far (UTC). */
  hits_today: number
  /** Hits per day for the last 30 days, oldest first, today last. */
  hits_30d: number[]
  created_at: number
}
type Domain = Omit<DomainSummary, 'hits_today' | 'hits_30d'> & {
  default_keep_path: boolean
  default_keep_query: boolean
  state_changed_at: number
  dns: {
    checked_at: number | null
    next_check_at: number | null
    records: DnsRecord[]
  }
  certificate: {
    checked_at: number | null
    not_after: number | null
    issuer: string | null
    error: 'handshake_failed' | 'handshake_timeout' | 'name_mismatch' | 'expired' | null
    /** The last error Caddy logged while it tried to get a certificate, see the lifecycle contract's failure reason. Cleared when the domain turns active. */
    issuance_error: {
      reason: 'caa' | 'rate_limited' | 'challenge_failed' | 'unauthorized' | 'other'
      /** Caddy's message as it logged it. */
      message: string
      failed_at: number
    } | null
  }
  /** true while another project claims this domain. */
  transfer_pending: boolean
  updated_at: number
}
/** One record of the expected records table of the lifecycle contract, with what the last check found. */
type DnsRecord = {
  name: string
  type: 'A' | 'AAAA' | 'CNAME' | 'TXT'
  /** Empty for an AAAA record that must not exist. */
  expected: string[]
  found: string[]
  status: 'ok' | 'missing' | 'wrong' | 'unexpected'
  /** false while the two resolvers answer differently. */
  resolvers_agree: boolean
}
type DomainCreate = {
  name: string
  default_target: string
  include_www?: boolean // true
  default_status?: 301 | 302 | 307 | 308 // 301
  default_keep_path?: boolean // false
  default_keep_query?: boolean // false
}
type DomainUpdate = Partial<Omit<DomainCreate, 'name'>>
type Transfer = {
  id: string
  domain_name: string
  /** "incoming": this project claims the domain. "outgoing": another project claims a domain of this one. */
  direction: 'incoming' | 'outgoing'
  /** The TXT record to set. null on an outgoing transfer. */
  record: DnsRecord | null
  checked_at: number | null
  next_check_at: number | null
  created_at: number
}
type DomainOrTransfer = { domain: Domain | null; transfer: Transfer | null }
type TestResult = {
  normalized_path: string
  matched: 'exact' | 'prefix' | 'regex' | 'default'
  rule_id: string | null
  status: 301 | 302 | 307 | 308
  location: string
}
```

| Method | Path | Role | Request | Response |
| --- | --- | --- | --- | --- |
| `GET` | `/api/v1/domains` | any | Query `q`, `state` | 200 `Page<DomainSummary>`, paged: the domains of every project the caller sees |
| `GET` | `/api/v1/projects/{project_id}/domains` | viewer | Query `q`, `state` | 200 `Page<DomainSummary>`, paged |
| `POST` | `/api/v1/projects/{project_id}/domains` | manager | `DomainCreate` | 201 `DomainOrTransfer` |
| `GET` | `/api/v1/domains/{domain_id}` | viewer | | 200 `Domain` |
| `PATCH` | `/api/v1/domains/{domain_id}` | editor, and manager when `include_www` is in the body | `DomainUpdate` | 200 `Domain` |
| `DELETE` | `/api/v1/domains/{domain_id}` | manager | | 204 |
| `POST` | `/api/v1/domains/{domain_id}/check` | manager | none | 200 `Domain` |
| `POST` | `/api/v1/domains/{domain_id}/move` | admin | `{ project_id: string }` | 200 `Domain` |
| `POST` | `/api/v1/domains/{domain_id}/test` | viewer | `{ url: string }` | 200 `TestResult` |
| `GET` | `/api/v1/projects/{project_id}/transfers` | manager | | 200 `Page<Transfer>` |
| `POST` | `/api/v1/projects/{project_id}/transfers/{transfer_id}/check` | manager | none | 200 `DomainOrTransfer` |
| `DELETE` | `/api/v1/projects/{project_id}/transfers/{transfer_id}` | manager | | 204 |

- Domain lists sort domains that need attention first (any state but `active`, or `dns_ok` false), then by name. `q` matches a part of the name, `state` one `DomainState`.
- **Adding.** `name` is lowercased and stored as punycode. A free name creates the domain in `pending_dns` and answers `{ domain, transfer: null }`. A name another project holds creates a transfer and answers `{ domain: null, transfer }`. The rest of the body is ignored then, because the domain moves with its settings and rules. The admin host and names that are not hostnames are refused with `validation`.
- **Transfers.** `pending_transfer` of the lifecycle contract is a `Transfer`, not a `DomainState`: the domain keeps serving from the project that holds it. When the TXT record resolves, the domain moves, the transfer is gone, and `check` answers `{ domain, transfer: null }`. Only the claiming project can `check` or `DELETE` a transfer. The holding project lists it as `outgoing` and gets 404 on both calls.
- **Check now.** `check` runs one DNS check, and for `issuing`, `active` and `cert_failed` domains one certificate check, before it answers.
- **Move.** The admin's direct move of [0004](../decisions/0004-domain-ownership.md). It drops pending transfers of the domain.
- **Test.** `url` is an absolute URL on the domain or its `www`, or a path starting with `/`. The answer comes from the live snapshot, the same code path as a real request, and counts no hit.
- **Removing.** Deletes the domain's rules, counters and transfers.
- Changing `default_target` or a rule to a target that loops back to the same domain and path is refused with `validation` on that field.

## Rules

```ts
type RuleKind = 'exact' | 'prefix' | 'regex'
type Rule = {
  id: string
  domain_id: string
  kind: RuleKind
  source: string
  target: string
  status: 301 | 302 | 307 | 308
  keep_query: boolean
  /** 1, 2, 3 ... among the regex rules of the domain. 0 on exact and prefix rules. */
  position: number
  enabled: boolean
  /** Hits in the `from` to `to` range of the request, by default the last 30 days. */
  hits: number
  created_at: number
  updated_at: number
}
type RuleInput = {
  kind: RuleKind
  source: string
  target: string
  status?: 301 | 302 | 307 | 308 // 301
  keep_query?: boolean // false
  enabled?: boolean // true
}
type RuleSet = {
  /** Left out: the domain's default stays as it is. */
  default?: { target: string; status: 301 | 302 | 307 | 308; keep_path: boolean; keep_query: boolean }
  /** Regex rules get their position from their order here. */
  rules: RuleInput[]
}
type ReplaceResult = {
  dry_run: boolean
  added: number
  changed: number
  removed: number
  unchanged: number
  default_changed: boolean
  /** The first 1,000 differences. */
  changes: RuleChange[]
  changes_truncated: boolean
  /** Only on a dry run of an invalid body: up to 100 problems. A real write answers 422 with the first. */
  errors: { field: string; message: string }[]
}
type RuleChange = {
  change: 'added' | 'changed' | 'removed'
  kind: RuleKind
  source: string
  before: Omit<RuleInput, 'kind' | 'source'> | null
  after: Omit<RuleInput, 'kind' | 'source'> | null
}
```

| Method | Path | Role | Request | Response |
| --- | --- | --- | --- | --- |
| `GET` | `/api/v1/domains/{domain_id}/rules` | viewer | Query `kind`, `q`, `enabled`, `sort`, `from`, `to` | 200 `Page<Rule>`, paged |
| `POST` | `/api/v1/domains/{domain_id}/rules` | editor | `RuleInput` | 201 `Rule`, or 409 `rule_exists` |
| `PUT` | `/api/v1/domains/{domain_id}/rules` | editor | `RuleSet` as JSON, or CSV. Query `dry_run` | 200 `ReplaceResult` |
| `GET` | `/api/v1/domains/{domain_id}/rules.csv` | viewer | | 200 `text/csv` |
| `PUT` | `/api/v1/domains/{domain_id}/rules/order` | editor | `{ rule_ids: string[] }` | 204 |
| `GET` | `/api/v1/domains/{domain_id}/rules/{rule_id}` | viewer | Query `from`, `to` | 200 `Rule` |
| `PATCH` | `/api/v1/domains/{domain_id}/rules/{rule_id}` | editor | `Partial<RuleInput>` | 200 `Rule`, or 409 `rule_exists` |
| `DELETE` | `/api/v1/domains/{domain_id}/rules/{rule_id}` | editor | | 204 |

- **Listing.** `sort=order` (the default) lists exact rules by source, then prefix rules by source, then regex rules by position. `sort=hits` lists the busiest first. `q` matches a part of source or target, `kind` one `RuleKind`, `enabled` is `true` or `false`.
- **Validation.** Sources and targets follow the [redirect rules contract](redirect-rules.md): an exact source is a path starting with `/`, stored as entered and matched by its normalized key, a prefix source ends in `/*`, a regex source compiles. A target is an absolute `http` or `https` URL. A domain has at most one rule per `kind` and normalized source. A domain's enabled regex rules must compile together within the engine's size limit; the rule that crosses it is refused with 422 `validation` and field code `regex_set_too_large`.
- **Creating and reordering.** A new regex rule goes last. `rules/order` takes the ids of all regex rules of the domain in their new order, and anything else is refused with `validation`. Disabling a rule is `PATCH` with `{ enabled: false }`.
- **Replacing.** `PUT` swaps the whole rule set in one transaction and writes one audit entry with the counts. Rules are matched to existing ones by `kind` and `source`. A matched rule keeps its id and its counters, a rule missing from the body is deleted. Sending the same body twice changes nothing the second time.
- **Dry run.** `dry_run=true` validates and answers the same `ReplaceResult` without writing. It is the import preview of the UI and needs the same role as the write.
- **Live.** Every rule write rebuilds the domain's snapshot before the call answers.

### CSV

`PUT` with `Content-Type: text/csv` and `rules.csv` use one format: UTF-8, comma separated, RFC 4180 quoting, and this header line:

```
type,source,target,status,keep_path,keep_query,enabled
```

| Column | Values |
| --- | --- |
| `type` | `default`, `exact`, `prefix` or `regex` |
| `source` | As in `RuleInput`. Empty for `default` |
| `target` | As in `RuleInput` |
| `status` | 301, 302, 307 or 308. Empty means 301 |
| `keep_path` | `true` or `false`, empty means `false`. On `default` it is `default_keep_path`. On `prefix`, `true` means the target appends the remainder: the import adds `/*` to a target that lacks it, and the export writes both. `true` on `exact` or `regex` is refused |
| `keep_query` | `true` or `false`, empty means `false` |
| `enabled` | Optional column. `true` or `false`, empty or missing means `true`. Ignored on `default` |

- At most one `default` row. It maps to `RuleSet.default`. Without one, the domain's default stays.
- Regex rows keep their order in the file as their position.
- The export writes every rule with its `enabled` value. An import without the `enabled` column enables every rule it writes; rules missing from the file are removed, and the dry run lists them as removed.
- On a dry run, `errors[].field` is `rules[<n>].<column>` with `<n>` counting data rows from 0.

## Stats and unmatched paths

```ts
type DomainStats = {
  from: string
  to: string
  /** One entry per day of the range, days without hits included. */
  days: { day: string; rule_hits: number; default_hits: number; unmatched_hits: number }[]
}
type RuleStats = { from: string; to: string; days: { day: string; hits: number }[] }
type UnmatchedPath = { path: string; hits: number; last_day: string }
```

| Method | Path | Role | Request | Response |
| --- | --- | --- | --- | --- |
| `GET` | `/api/v1/domains/{domain_id}/stats` | viewer | Query `from`, `to` | 200 `DomainStats` |
| `GET` | `/api/v1/domains/{domain_id}/rules/{rule_id}/stats` | viewer | Query `from`, `to` | 200 `RuleStats` |
| `GET` | `/api/v1/domains/{domain_id}/unmatched` | viewer | Query `from`, `to` | 200 `Page<UnmatchedPath>`, paged, most hits first |

- `from` and `to` are days, both included. Left out, the range is the last 30 days up to today.
- `rule_hits` are answers from a rule, `default_hits` answers from the default target. `unmatched_hits` is the part of `default_hits` whose path was not `/`. It also counts paths beyond the daily cap of 1,000 distinct paths, which the unmatched list cannot show.
- Counters are flushed every 5 seconds, so today's numbers lag by up to that. Data older than 13 months is gone.

## Audit log

```ts
type AuditEntry = {
  id: string
  at: number
  actor: { kind: 'user' | 'token' | 'cli' | 'system'; id: string | null; name: string }
  /** See the action table below. */
  action: string
  target: { kind: string; id: string | null; label: string }
  /** JSON of the changed fields before and after. null on create or delete, and a summary for bulk writes. */
  before: object | null
  after: object | null
}
```

| Method | Path | Role | Request | Response |
| --- | --- | --- | --- | --- |
| `GET` | `/api/v1/projects/{project_id}/audit` | owner | Query `domain_id` | 200 `Page<AuditEntry>`, paged, newest first |
| `GET` | `/api/v1/admin/audit` | admin | | 200 `Page<AuditEntry>`, paged, newest first: entries that belong to no project |

Every write route writes one entry, except the ceremony `start` calls, sign-in, sign-out, `lookup`, the URL tester and "Check now" (they change no stored data; a check that finishes a transfer writes the move entries). A write that changes nothing writes no entry. Actor `cli` is a command on the host, `system` the lifecycle worker.

| Scope | Actions |
| --- | --- |
| Project | `project.update`, `member.join`, `member.update`, `member.remove`, `invite.create`, `invite.revoke`, `token.create`, `token.revoke`, `domain.add`, `domain.update`, `domain.remove`, `domain.move_in`, `domain.move_out`, `transfer.start`, `transfer.cancel`, `rule.create`, `rule.update`, `rule.delete`, `rule.reorder`, `rule.replace` |
| Instance | `project.create`, `project.delete`, `user.create`, `user.update`, `user.remove`, `user.recovery_link`, `invite.create`, `invite.revoke`, `settings.update`, `account.update`, `passkey.add`, `passkey.rename`, `passkey.remove`, `session.revoke` |

A finished transfer and an admin's move write `domain.move_out` in the old project and `domain.move_in` in the new one. Secrets, tokens and passkey material never appear in `before` or `after`.

## Admin

```ts
type AdminUser = {
  id: string
  email: string
  name: string
  is_admin: boolean
  created_at: number
  last_seen_at: number | null
  passkey_count: number
  memberships: { project_id: string; project_name: string; role: Role }[]
}
type AdminProject = {
  id: string
  name: string
  created_at: number
  domain_count: number
  member_count: number
  /** Names of the owners. */
  owners: string[]
}
type Settings = {
  public_url: string
  /** The addresses DNS checks expect. null until an admin sets them. */
  public_ipv4: string | null
  public_ipv6: string | null
  /** What the instance detected at start, to offer for confirmation. */
  detected_ipv4: string | null
  detected_ipv6: string | null
  dns_resolvers: string[]
  invite_ttl_days: number
  recovery_ttl_hours: number
  version: string
}
```

| Method | Path | Role | Request | Response |
| --- | --- | --- | --- | --- |
| `GET` | `/api/v1/admin/users` | admin | Query `q` | 200 `Page<AdminUser>`, paged |
| `GET` | `/api/v1/admin/users/{user_id}` | admin | | 200 `AdminUser` |
| `PATCH` | `/api/v1/admin/users/{user_id}` | admin | `{ is_admin: boolean }` | 200 `AdminUser`, or 409 `last_admin` |
| `DELETE` | `/api/v1/admin/users/{user_id}` | admin | | 204, or 409 `last_admin`, `last_owner` |
| `GET` | `/api/v1/admin/projects` | admin | Query `q` | 200 `Page<AdminProject>`, paged |
| `GET` | `/api/v1/admin/settings` | admin | | 200 `Settings` |
| `PATCH` | `/api/v1/admin/settings` | admin | `{ public_ipv4?: string \| null, public_ipv6?: string \| null }` | 200 `Settings` |

- Removing a user ends their sessions and removes their passkeys, memberships and the invites they created. It is refused with `last_owner` while they are the only owner of a project.
- Only `public_ipv4` and `public_ipv6` can be changed here. The other settings come from the service's configuration. Changing an address rechecks the DNS of every domain.
- Without a public address no DNS check can pass, so a fresh instance asks its admin to confirm the detected addresses first.

## Outside `/api/v1`

- `GET /health` on the admin listener answers 200 without authentication.
- `GET /internal/tls-allowed` is Caddy's ask endpoint, see the [domain lifecycle contract](domain-lifecycle.md#the-ask-endpoint).

## Left out of the first release

- Changing a user's email, and leaving a project on one's own.
- Adding an existing user to a project without an invite.
- Expiry dates on API tokens.
- Expiry or rejection of a pending transfer.
- Stats summed over a project or the instance, and live request rates.
- Rate limits other than "Check now".
- Serving the OpenAPI file from the instance. It ships in the repository and the release.
