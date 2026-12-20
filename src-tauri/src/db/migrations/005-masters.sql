-- The mastered version of one original file. The original itself never changes.
CREATE TABLE IF NOT EXISTS song_masters (
    id TEXT PRIMARY KEY,
    song_id TEXT NOT NULL REFERENCES songs(id),
    source TEXT NOT NULL,
    options TEXT NOT NULL,
    status TEXT NOT NULL,
    error TEXT,
    file TEXT,
    result TEXT,
    created_at TEXT NOT NULL,
    finished_at TEXT,
    UNIQUE (song_id, source)
);
CREATE INDEX IF NOT EXISTS song_masters_queue ON song_masters(status, created_at);
