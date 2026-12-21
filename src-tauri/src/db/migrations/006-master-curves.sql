-- Target curves for mastering that people computed from songs. The songs are not recorded.
CREATE TABLE IF NOT EXISTS master_curves (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE,
    levels TEXT NOT NULL,
    created_at TEXT NOT NULL
);
