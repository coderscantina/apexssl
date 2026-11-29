-- Identity, projects and access: the tables of docs/contracts/storage.md, section 0002_identity.sql.
-- Creates tables only, so it runs on a database with live data.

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
    role       TEXT NOT NULL CHECK (role IN ('owner', 'editor', 'viewer')),
    created_at INTEGER NOT NULL,
    PRIMARY KEY (project_id, user_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX memberships_user ON memberships (user_id);

CREATE TABLE invites (
    id         BLOB PRIMARY KEY CHECK (length(id) = 16),
    token_hash BLOB NOT NULL UNIQUE CHECK (length(token_hash) = 32),
    project_id BLOB REFERENCES projects (id) ON DELETE CASCADE,   -- NULL: instance admin invite
    role       TEXT NOT NULL CHECK (role IN ('owner', 'editor', 'viewer', 'admin')),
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
