-- Recordings that people collect and describe for training an adapter.
CREATE TABLE IF NOT EXISTS training_datasets (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    trigger_word TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);
-- One recording with the app's own copy of its file. The side of the split belongs to the
-- recording, so all of its clips share it. Without a chosen usage right it is not ready.
-- The origin names the models behind a song of the library and is empty for files.
CREATE TABLE IF NOT EXISTS training_recordings (
    id TEXT PRIMARY KEY,
    dataset_id TEXT NOT NULL REFERENCES training_datasets(id) ON DELETE CASCADE,
    audio_hash TEXT NOT NULL,
    name TEXT NOT NULL,
    seconds REAL NOT NULL,
    peaks TEXT NOT NULL,
    split TEXT NOT NULL CHECK (split IN ('train','held_out')),
    usage_right TEXT CHECK (usage_right IN ('own','permission','public_domain')),
    language TEXT NOT NULL DEFAULT '',
    bpm INTEGER NOT NULL DEFAULT 0,
    musical_key TEXT NOT NULL DEFAULT '',
    origin TEXT,
    UNIQUE (dataset_id, audio_hash)
);
-- A section of a recording with its own description.
CREATE TABLE IF NOT EXISTS training_clips (
    id TEXT PRIMARY KEY,
    recording_id TEXT NOT NULL REFERENCES training_recordings(id) ON DELETE CASCADE,
    start_second REAL NOT NULL,
    end_second REAL NOT NULL,
    caption TEXT NOT NULL DEFAULT '',
    lyrics TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS training_clips_recording ON training_clips(recording_id);
