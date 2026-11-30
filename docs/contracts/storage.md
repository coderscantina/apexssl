# Storage contract

This contract owns the SQLite schema: every table, column, key, index and foreign key of the first release, and which migration creates it. It covers the records of the [redirect rules](redirect-rules.md), [domain lifecycle](domain-lifecycle.md) and [access](access.md) contracts, the counters and audit log of [0006](../decisions/0006-stats-and-audit.md), and what `webauthn-rs` needs for passkeys ([0002](../decisions/0002-passkeys-and-invites.md)). The [API contract](api.md) names the wire shape of each record.

The engine role integrates the migrations ([workflow](../development-workflow.md#shared-changes)). A change to a table here goes to the integration role first.

## Conventions

- One SQLite file in the data directory, opened in WAL mode with foreign keys on. Every table is `STRICT`.
- **Ids** are UUIDv7 values stored as 16-byte `BLOB`s, the way sqlx maps `uuid::Uuid` for SQLite. A v7 id sorts by creation time, so the primary key also orders the audit log and feeds cursors. Holocron stores ids as text. ApexSSL does not, because ids repeat in every counter row.
- **Times** are `INTEGER` Unix milliseconds in columns ending in `_at`.
- **Days** are `INTEGER` days since 1970-01-01 in UTC, in columns named `day`. `date(day * 86400, 'unixepoch')` prints one.
- **Booleans** are `INTEGER` 0 or 1 with a `CHECK`.
- **JSON** is stored as `TEXT`.
- **Secrets** (session, invite, recovery and API tokens) are 32 random bytes, sent as 43 base64url characters. Only their SHA-256 digest is stored, as a 32-byte `BLOB` in `token_hash`, computed over the characters as sent (for an API token over the part after `apx_`).
- The redirect path reads none of these tables. It reads the in-memory snapshot, which is built from `domains` and `rules` at start and after each write.

## Migrations

| Migration | Owner | Tables |
| --- | --- | --- |
| `0001` | Engine | Reserved for the workspace scaffold's baseline. No table of this contract |
| `0002_identity.sql` | Identity | `users`, `projects`, `passkeys`, `sessions`, `memberships`, `invites`, `recovery_links`, `webauthn_challenges`, `api_tokens`, `audit_log` |
| `0003_redirects.sql` | Engine | `instance_settings`, `domains`, `domain_checks`, `domain_transfers`, `rules`, `rule_hits`, `domain_hits`, `unmatched_paths` |
| `0004_issuance_error.sql` | Engine | Adds the last issuance error to `domain_checks` |

`0003` references `projects` and `users` of `0002`, so it runs second. Both create tables only and need no data step. `0004` adds nullable columns and a trigger, so it runs on live data.

## 0002_identity.sql

### Users and passkeys

```sql
CREATE TABLE users (
    id           BLOB PRIMARY KEY CHECK (length(id) = 16),
    email        TEXT NOT NULL UNIQUE,              -- trimmed and lowercased
    name         TEXT NOT NULL,
    is_admin     INTEGER NOT NULL DEFAULT 0 CHECK (is_admin IN (0, 1)),
    theme        TEXT NOT NULL DEFAULT 'system' CHECK (theme IN ('system', 'light', 'dark')),
    accent       TEXT NOT NULL DEFAULT 'fuchsia' CHECK (accent IN ('fuchsia', 'mint')),
    created_at   INTEGER NOT NULL,
    last_seen_at INTEGER
) STRICT;

CREATE TABLE projects (
    id         BLOB PRIMARY KEY CHECK (length(id) = 16),
    name       TEXT NOT NULL,
    created_at INTEGER NOT NULL
) STRICT;

CREATE TABLE passkeys (
    id            BLOB PRIMARY KEY CHECK (length(id) = 16),
    user_id       BLOB NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    credential_id BLOB NOT NULL UNIQUE,             -- the WebAuthn credential id, raw bytes
    name          TEXT NOT NULL,
    passkey       TEXT NOT NULL,                    -- webauthn-rs `Passkey` as JSON
    created_at    INTEGER NOT NULL,
    last_used_at  INTEGER
) STRICT;

CREATE INDEX passkeys_user ON passkeys (user_id);
```

- `users.id` is the WebAuthn user handle. `webauthn-rs` takes it as a `Uuid` and hands it back at sign-in.
- `users.email` is the account's unique name: the passkey's user name, the handle for `apexssl recover <user>`, and what an admin searches for. Nothing is ever sent to it.
- `passkeys.passkey` holds the public key, the signature counter and the backup flags. The unique `credential_id` enforces that a credential belongs to one user.
- Project names are not unique.

### Sessions and memberships

```sql
CREATE TABLE sessions (
    id           BLOB PRIMARY KEY CHECK (length(id) = 16),
    token_hash   BLOB NOT NULL UNIQUE CHECK (length(token_hash) = 32),
    user_id      BLOB NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    passkey_id   BLOB NOT NULL REFERENCES passkeys (id) ON DELETE CASCADE,
    created_at   INTEGER NOT NULL,
    last_seen_at INTEGER NOT NULL,
    expires_at   INTEGER NOT NULL
) STRICT;

CREATE INDEX sessions_user ON sessions (user_id);
CREATE INDEX sessions_passkey ON sessions (passkey_id);

CREATE TABLE memberships (
    project_id BLOB NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    user_id    BLOB NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    role       TEXT NOT NULL CHECK (role IN ('owner', 'manager', 'editor', 'viewer')),
    created_at INTEGER NOT NULL,
    PRIMARY KEY (project_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX memberships_user ON memberships (user_id);
```

- `sessions.passkey_id` is the passkey that opened the session. Removing a passkey removes its sessions through the cascade.
- `expires_at` is `created_at` plus 30 days. `last_seen_at` here and on `users` is written at most once a minute per session.
- "At least one owner" and "at least one admin" are checked in the transaction that changes a role or removes a user.

### Invites and recovery links

```sql
CREATE TABLE invites (
    id         BLOB PRIMARY KEY CHECK (length(id) = 16),
    token_hash BLOB NOT NULL UNIQUE CHECK (length(token_hash) = 32),
    project_id BLOB REFERENCES projects (id) ON DELETE CASCADE,   -- NULL: instance admin invite
    role       TEXT NOT NULL CHECK (role IN ('owner', 'manager', 'editor', 'viewer', 'admin')),
    email      TEXT,                                               -- a note, nothing is sent
    created_by BLOB REFERENCES users (id) ON DELETE CASCADE,      -- NULL: `apexssl invite` on the host
    created_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL,
    used_by    BLOB REFERENCES users (id) ON DELETE SET NULL,
    used_at    INTEGER,
    revoked_at INTEGER,
    CHECK ((project_id IS NULL) = (role = 'admin'))
) STRICT;

CREATE INDEX invites_project ON invites (project_id);
CREATE INDEX invites_created_by ON invites (created_by);

CREATE TABLE recovery_links (
    id         BLOB PRIMARY KEY CHECK (length(id) = 16),
    token_hash BLOB NOT NULL UNIQUE CHECK (length(token_hash) = 32),
    user_id    BLOB NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_by BLOB REFERENCES users (id) ON DELETE SET NULL,     -- NULL: `apexssl recover` on the host
    created_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL,
    used_at    INTEGER
) STRICT;

CREATE INDEX recovery_links_user ON recovery_links (user_id);
```

- An invite is pending while `used_at` and `revoked_at` are NULL and `expires_at` is ahead. Used and revoked rows stay until they expire, so a dead link can say why.
- Removing a user removes the invites they created, pending or not.
- Creating a recovery link deletes the user's earlier unused ones.

### WebAuthn challenges

```sql
CREATE TABLE webauthn_challenges (
    id               BLOB PRIMARY KEY CHECK (length(id) = 16),
    purpose          TEXT NOT NULL CHECK (purpose IN ('sign_in', 'add_passkey', 'invite', 'recovery')),
    state            TEXT NOT NULL,                 -- webauthn-rs ceremony state as JSON
    user_id          BLOB CHECK (user_id IS NULL OR length(user_id) = 16),
    email            TEXT,
    name             TEXT,
    invite_id        BLOB REFERENCES invites (id) ON DELETE CASCADE,
    recovery_link_id BLOB REFERENCES recovery_links (id) ON DELETE CASCADE,
    created_at       INTEGER NOT NULL,
    expires_at       INTEGER NOT NULL
) STRICT;
```

`id` is the `challenge_id` of the API. A row lives from `start` to `finish`, at most 5 minutes, and `finish` deletes it in the transaction that verifies the credential.

| `purpose` | `state` holds | `user_id` | `email`, `name` | Link column |
| --- | --- | --- | --- | --- |
| `sign_in` | `DiscoverableAuthentication` | NULL | NULL | none |
| `add_passkey` | `PasskeyRegistration` | The signed-in user | NULL | none |
| `invite` | `PasskeyRegistration` | The id the new user gets at `finish` | From the `start` request | `invite_id` |
| `recovery` | `PasskeyRegistration` | The link's user | NULL | `recovery_link_id` |

`user_id` has no foreign key, because for an invite the user does not exist yet. The new user's id is fixed at `start` because the authenticator stores it as the user handle.

How `webauthn-rs` 0.6.2 is used:

- Features `conditional-ui` (for `start_discoverable_authentication`) and `danger-allow-state-serialisation` (to store ceremony state here). The state never leaves the server, which is the case the feature's warning allows.
- Relying party id is the host of `APEXSSL_PUBLIC_URL`, the origin is that URL.
- Registration: `start_passkey_registration(users.id, email, name, existing credential ids)`. It asks for user verification but does not require a discoverable credential, so the server sets `authenticator_selection.resident_key` to `Required` on the options before sending them. Sign-in is usernameless and would not find any other kind.
- `finish_passkey_registration` returns the `Passkey` to store.
- Sign-in: `start_discoverable_authentication`, then `identify_discoverable_authentication` yields `users.id` and the credential id, then `finish_discoverable_authentication_v2` with the stored `Passkey`. When `Passkey::update_credential` reports a change, the row's `passkey` JSON is written back.

### API tokens

```sql
CREATE TABLE api_tokens (
    id           BLOB PRIMARY KEY CHECK (length(id) = 16),
    project_id   BLOB NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    name         TEXT NOT NULL,
    role         TEXT NOT NULL CHECK (role IN ('editor', 'viewer')),
    prefix       TEXT NOT NULL,                     -- first 12 characters of the secret, `apx_` included
    token_hash   BLOB NOT NULL UNIQUE CHECK (length(token_hash) = 32),
    created_by   BLOB REFERENCES users (id) ON DELETE SET NULL,
    created_at   INTEGER NOT NULL,
    last_used_at INTEGER
) STRICT;

CREATE INDEX api_tokens_project ON api_tokens (project_id);
```

Revoking a token deletes its row. `last_used_at` is written at most once a minute per token.

### Audit log

```sql
CREATE TABLE audit_log (
    id           BLOB PRIMARY KEY CHECK (length(id) = 16),
    project_id   BLOB REFERENCES projects (id) ON DELETE CASCADE,  -- NULL: instance scope
    at           INTEGER NOT NULL,
    actor_kind   TEXT NOT NULL CHECK (actor_kind IN ('user', 'token', 'cli', 'system')),
    actor_id     BLOB,                              -- users.id or api_tokens.id, NULL for cli and system
    actor_name   TEXT NOT NULL,
    action       TEXT NOT NULL,                     -- see the action table of the API contract
    target_kind  TEXT NOT NULL,
    target_id    BLOB,
    target_label TEXT NOT NULL,
    domain_id    BLOB,                              -- set on domain and rule entries, for filtering
    before       TEXT,                              -- JSON
    after        TEXT                               -- JSON
) STRICT;

CREATE INDEX audit_log_project ON audit_log (project_id, id);
CREATE INDEX audit_log_domain ON audit_log (domain_id, id) WHERE domain_id IS NOT NULL;
```

- An entry is written in the transaction of the write it records.
- `actor_id`, `target_id` and `domain_id` are not foreign keys, and `actor_name` and `target_label` are copies, so an entry still reads after its user, token, domain or rule is gone.
- Entries of a project go when the project is deleted ([0006](../decisions/0006-stats-and-audit.md)). The deletion itself is an instance entry.
- A domain move writes one entry in each project. Earlier entries of the domain stay with the project that made them.
- A bulk rule replace writes one entry whose `after` holds the counts and the first 100 changes.

## 0003_redirects.sql

### Instance settings

```sql
CREATE TABLE instance_settings (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    public_ipv4 TEXT,
    public_ipv6 TEXT,
    updated_at  INTEGER NOT NULL
) STRICT;

INSERT INTO instance_settings (id, updated_at) VALUES (1, 0);
```

One row. It holds the addresses an admin confirmed, which are the only addresses DNS checks compare against. Detected addresses are not stored. Resolvers, link lifetimes and the public URL are service configuration, not rows.

### Domains

```sql
CREATE TABLE domains (
    id                 BLOB PRIMARY KEY CHECK (length(id) = 16),
    project_id         BLOB NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    name               TEXT NOT NULL UNIQUE,        -- lowercased, IDN as punycode
    include_www        INTEGER NOT NULL DEFAULT 1 CHECK (include_www IN (0, 1)),
    default_target     TEXT NOT NULL,
    default_status     INTEGER NOT NULL DEFAULT 301 CHECK (default_status IN (301, 302, 307, 308)),
    default_keep_path  INTEGER NOT NULL DEFAULT 0 CHECK (default_keep_path IN (0, 1)),
    default_keep_query INTEGER NOT NULL DEFAULT 0 CHECK (default_keep_query IN (0, 1)),
    state              TEXT NOT NULL DEFAULT 'pending_dns'
                       CHECK (state IN ('pending_dns', 'misconfigured', 'issuing', 'active', 'cert_failed')),
    state_changed_at   INTEGER NOT NULL,
    created_by         BLOB REFERENCES users (id) ON DELETE SET NULL,
    created_at         INTEGER NOT NULL,
    updated_at         INTEGER NOT NULL
) STRICT;

CREATE INDEX domains_project ON domains (project_id, name);
```

- The columns `name` to `default_keep_query` are the domain record of the redirect rules contract.
- `UNIQUE (name)` keeps a name to one project. The `www` overlap (`www.example.com` beside `example.com` with `include_www`) is checked in the transaction that adds a domain or sets `include_www`.
- `pending_transfer` is not a value of `state`. A claim by another project is a row in `domain_transfers`, and the domain keeps its state where it is.
- Deleting a project deletes its domains and everything below them.

### DNS and certificate check state

```sql
CREATE TABLE domain_checks (
    domain_id         BLOB PRIMARY KEY REFERENCES domains (id) ON DELETE CASCADE,
    dns_ok            INTEGER NOT NULL DEFAULT 0 CHECK (dns_ok IN (0, 1)),
    dns_checked_at    INTEGER,
    dns_next_check_at INTEGER,                      -- NULL: nothing scheduled
    dns_backoff_from  INTEGER NOT NULL,             -- the change the recheck backoff counts from
    dns_records       TEXT,                         -- JSON: {"<name> <TYPE>": [answer per resolver, null when it failed]}
    cert_checked_at   INTEGER,
    cert_next_check_at INTEGER,
    cert_not_after    INTEGER,
    cert_issuer       TEXT,
    cert_error        TEXT CHECK (cert_error IN ('handshake_failed', 'handshake_timeout', 'name_mismatch', 'expired'))
) STRICT, WITHOUT ROWID;

CREATE INDEX domain_checks_dns_due ON domain_checks (dns_next_check_at) WHERE dns_next_check_at IS NOT NULL;
CREATE INDEX domain_checks_cert_due ON domain_checks (cert_next_check_at) WHERE cert_next_check_at IS NOT NULL;

CREATE TABLE domain_transfers (
    id            BLOB PRIMARY KEY CHECK (length(id) = 16),
    domain_id     BLOB NOT NULL REFERENCES domains (id) ON DELETE CASCADE,
    to_project_id BLOB NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    token         TEXT NOT NULL,                    -- the value after `apexssl-verify=`
    created_by    BLOB REFERENCES users (id) ON DELETE SET NULL,
    created_at    INTEGER NOT NULL,
    checked_at    INTEGER,
    next_check_at INTEGER NOT NULL,
    backoff_from  INTEGER NOT NULL,
    found         TEXT,                             -- JSON: TXT values the last check saw
    UNIQUE (domain_id, to_project_id)
) STRICT;

CREATE INDEX domain_transfers_project ON domain_transfers (to_project_id);
CREATE INDEX domain_transfers_due ON domain_transfers (next_check_at);
```

- `domain_checks` has one row per domain, written with it. It is apart from `domains` so the lifecycle worker's writes do not touch the rows the snapshot is built from.
- `dns_ok` is the result of the last DNS check. An `active` domain with `dns_ok = 0` is the "Invalid configuration" case of the lifecycle contract.
- The expected records are not stored. They follow from the domain and `instance_settings` at read time.
- The certificate columns are filled by the handshake check of the [Caddy integration](domain-lifecycle.md#certificate-state). `cert_not_after` is the earlier expiry of the apex and `www` certificates.
- A transfer token is stored in plain text, because its holder publishes it in DNS.
- A finished or cancelled transfer deletes its row. An admin's move deletes every transfer of the domain.

## 0004_issuance_error.sql

The last error Caddy logged for a domain ([0009](../decisions/0009-caddy-certificate-errors.md), [failure reason](domain-lifecycle.md#failure-reason)).

```sql
ALTER TABLE domain_checks ADD COLUMN issuance_reason TEXT
    CHECK (issuance_reason IN ('caa', 'rate_limited', 'challenge_failed', 'unauthorized', 'other'));
ALTER TABLE domain_checks ADD COLUMN issuance_message TEXT;
ALTER TABLE domain_checks ADD COLUMN issuance_failed_at INTEGER;

CREATE TRIGGER domains_active_clears_issuance_error
AFTER UPDATE OF state ON domains
WHEN NEW.state = 'active' AND OLD.state <> 'active'
BEGIN
    UPDATE domain_checks
    SET issuance_reason = NULL, issuance_message = NULL, issuance_failed_at = NULL
    WHERE domain_id = NEW.id;
END;
```

- The columns live in `domain_checks` with the other check state, so a log entry never touches the rows the redirect snapshot is built from.
- The three columns are set together by the Caddy log listener and cleared together. `issuance_message` is Caddy's `error` field, cut to 2000 characters. `issuance_failed_at` is when the entry arrived.
- The trigger clears them when the domain turns `active`, whichever code path changes the state.

### Rules

```sql
CREATE TABLE rules (
    id         BLOB PRIMARY KEY CHECK (length(id) = 16),
    domain_id  BLOB NOT NULL REFERENCES domains (id) ON DELETE CASCADE,
    kind       TEXT NOT NULL CHECK (kind IN ('exact', 'prefix', 'regex')),
    source     TEXT NOT NULL,
    target     TEXT NOT NULL,
    status     INTEGER NOT NULL DEFAULT 301 CHECK (status IN (301, 302, 307, 308)),
    keep_query INTEGER NOT NULL DEFAULT 0 CHECK (keep_query IN (0, 1)),
    position   INTEGER NOT NULL DEFAULT 0,          -- order among regex rules, 0 on exact and prefix
    enabled    INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE (domain_id, kind, source)
) STRICT;
```

- The columns `kind` to `enabled` are the rule record of the redirect rules contract.
- The unique index is also the index for "rules of a domain" and for the default sort order. No other index is needed.
- Regex positions are rewritten as 1, 2, 3 in the transaction that creates, deletes or reorders a regex rule.

### Counters

```sql
CREATE TABLE rule_hits (
    rule_id BLOB NOT NULL REFERENCES rules (id) ON DELETE CASCADE,
    day     INTEGER NOT NULL,
    hits    INTEGER NOT NULL,
    PRIMARY KEY (rule_id, day)
) STRICT, WITHOUT ROWID;

CREATE TABLE domain_hits (
    domain_id      BLOB NOT NULL REFERENCES domains (id) ON DELETE CASCADE,
    day            INTEGER NOT NULL,
    rule_hits      INTEGER NOT NULL DEFAULT 0,      -- answers from any rule
    default_hits   INTEGER NOT NULL DEFAULT 0,      -- answers from the default target
    unmatched_hits INTEGER NOT NULL DEFAULT 0,      -- the part of default_hits with a path other than `/`
    PRIMARY KEY (domain_id, day)
) STRICT, WITHOUT ROWID;

CREATE TABLE unmatched_paths (
    domain_id BLOB NOT NULL REFERENCES domains (id) ON DELETE CASCADE,
    day       INTEGER NOT NULL,
    path      TEXT NOT NULL,                        -- normalized, without the query
    hits      INTEGER NOT NULL,
    PRIMARY KEY (domain_id, day, path)
) STRICT, WITHOUT ROWID;
```

- The flusher adds the in-memory counts every 5 seconds in one transaction, with an upsert per row (`hits = hits + excluded.hits`).
- `domain_hits.rule_hits` is kept beside `rule_hits` so a domain's totals survive the deletion of a rule, which takes its `rule_hits` rows with it.
- `unmatched_paths` holds at most 1,000 distinct paths per domain and day, and only paths of at most 1,024 bytes. Hits beyond either limit count in `domain_hits.unmatched_hits` only.
- A daily job (`stats::run`, once at start and then once per day) deletes counter rows older than 13 months, expired sessions, challenges, and invites and recovery links past their expiry, used and revoked ones included. The counter tables have no index on `day`: the job walks them in primary key ranges, a bounded batch per transaction, so no other write waits long.
- Removing a domain removes its rules and all three counters through the cascades.

## Contract records and their tables

| Record | Source | Table |
| --- | --- | --- |
| Domain record | [Redirect rules](redirect-rules.md#domain-record) | `domains` |
| Rule record | [Redirect rules](redirect-rules.md#rule-record) | `rules` |
| Hits and unmatched paths | [Redirect rules](redirect-rules.md#hits), [0006](../decisions/0006-stats-and-audit.md) | `rule_hits`, `domain_hits`, `unmatched_paths` |
| Lifecycle state | [Domain lifecycle](domain-lifecycle.md#states) | `domains.state`, `domain_checks`, `domain_transfers` |
| Expected records, public addresses | [Domain lifecycle](domain-lifecycle.md#expected-records) | `instance_settings`, `domain_transfers.token` |
| Users, admins, roles | [Access](access.md#principals) | `users`, `memberships` |
| API tokens | [Access](access.md#principals) | `api_tokens` |
| Invites | [Access](access.md#invites) | `invites` |
| Passkeys, recovery links, sessions | [0002](../decisions/0002-passkeys-and-invites.md) | `passkeys`, `webauthn_challenges`, `recovery_links`, `sessions` |
| Audit entries | [0006](../decisions/0006-stats-and-audit.md) | `audit_log` |
