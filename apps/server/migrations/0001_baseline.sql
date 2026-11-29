-- One row describing this installation.
CREATE TABLE instance (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    -- Unix milliseconds.
    created_at INTEGER NOT NULL,
    schema_note TEXT NOT NULL
) STRICT;

INSERT INTO instance (id, created_at, schema_note)
VALUES (1, unixepoch() * 1000, 'baseline');
