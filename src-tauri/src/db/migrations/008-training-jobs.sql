-- One training of an adapter. Its files lie in the job's own folder, so later changes to the
-- dataset do not affect it. A continued training keeps its row and waits again from queued_at on.
CREATE TABLE IF NOT EXISTS training_jobs (
    id TEXT PRIMARY KEY,
    dataset_id TEXT NOT NULL REFERENCES training_datasets(id) ON DELETE CASCADE,
    trainer TEXT NOT NULL,
    options TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('queued','running','stopping','stopped','done','failed')),
    phase TEXT CHECK (phase IN ('prepare','cache','train')),
    completed INTEGER NOT NULL DEFAULT 0,
    total INTEGER NOT NULL DEFAULT 0,
    error TEXT,
    error_clip TEXT,
    seconds REAL NOT NULL DEFAULT 0,
    peak_memory_bytes INTEGER,
    created_at TEXT NOT NULL,
    queued_at TEXT NOT NULL,
    finished_at TEXT
);
CREATE INDEX IF NOT EXISTS training_jobs_dataset ON training_jobs(dataset_id);
-- The folder is relative to the checkpoints of the job.
CREATE TABLE IF NOT EXISTS training_checkpoints (
    job_id TEXT NOT NULL REFERENCES training_jobs(id) ON DELETE CASCADE,
    step INTEGER NOT NULL,
    folder TEXT NOT NULL,
    PRIMARY KEY (job_id, step)
);
-- The curve of the loss, already averaged over neighbouring steps.
CREATE TABLE IF NOT EXISTS training_losses (
    job_id TEXT NOT NULL REFERENCES training_jobs(id) ON DELETE CASCADE,
    step INTEGER NOT NULL,
    loss REAL NOT NULL,
    PRIMARY KEY (job_id, step)
);
