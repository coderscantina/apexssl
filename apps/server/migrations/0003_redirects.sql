-- Redirect domains, their rules, lifecycle check state and hit counters
-- (docs/contracts/storage.md). References `projects` and `users` of 0002_identity.
-- Creates tables only, so it runs on a database with live data.

CREATE TABLE instance_settings (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    public_ipv4 TEXT,
    public_ipv6 TEXT,
    updated_at  INTEGER NOT NULL
) STRICT;

INSERT INTO instance_settings (id, updated_at) VALUES (1, 0);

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

CREATE TABLE domain_checks (
    domain_id         BLOB PRIMARY KEY REFERENCES domains (id) ON DELETE CASCADE,
    dns_ok            INTEGER NOT NULL DEFAULT 0 CHECK (dns_ok IN (0, 1)),
    dns_checked_at    INTEGER,
    dns_next_check_at INTEGER,                      -- NULL: nothing scheduled
    dns_backoff_from  INTEGER NOT NULL,             -- the change the recheck backoff counts from
    dns_records       TEXT,                         -- JSON: what each resolver answered per name and type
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
