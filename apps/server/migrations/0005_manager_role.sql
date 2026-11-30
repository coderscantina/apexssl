-- no-transaction
-- The manager role (docs/contracts/access.md): memberships and project invites may hold it.
-- SQLite cannot change a CHECK constraint, so both tables are rebuilt with their rows. Foreign
-- keys are off for the rebuild: dropping the old `invites` would otherwise cascade into the
-- `webauthn_challenges` that reference it. Runs on a database with live data.

PRAGMA foreign_keys = OFF;

BEGIN IMMEDIATE;

CREATE TABLE memberships_new (
    project_id BLOB NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    user_id    BLOB NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    role       TEXT NOT NULL CHECK (role IN ('owner', 'manager', 'editor', 'viewer')),
    created_at INTEGER NOT NULL,
    PRIMARY KEY (project_id, user_id)
) STRICT, WITHOUT ROWID;

INSERT INTO memberships_new (project_id, user_id, role, created_at)
SELECT project_id, user_id, role, created_at FROM memberships;

DROP TABLE memberships;
ALTER TABLE memberships_new RENAME TO memberships;
CREATE INDEX memberships_user ON memberships (user_id);

CREATE TABLE invites_new (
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

INSERT INTO invites_new
    (id, token_hash, project_id, role, email, created_by, created_at, expires_at, used_by, used_at, revoked_at)
SELECT id, token_hash, project_id, role, email, created_by, created_at, expires_at, used_by, used_at, revoked_at
FROM invites;

DROP TABLE invites;
ALTER TABLE invites_new RENAME TO invites;
CREATE INDEX invites_project ON invites (project_id);
CREATE INDEX invites_created_by ON invites (created_by);

COMMIT;

PRAGMA foreign_keys = ON;
