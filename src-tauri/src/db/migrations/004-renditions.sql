-- The same song rendered with another number of steps. The original shares its id with the song.
CREATE TABLE IF NOT EXISTS song_renditions (
    id TEXT PRIMARY KEY,
    song_id TEXT NOT NULL REFERENCES songs(id),
    steps INTEGER NOT NULL,
    status TEXT NOT NULL,
    error TEXT,
    file TEXT,
    result_meta TEXT,
    created_at TEXT NOT NULL,
    finished_at TEXT,
    UNIQUE (song_id, steps)
);
CREATE INDEX IF NOT EXISTS song_renditions_queue ON song_renditions(status, created_at);
