-- One piece of music in the listening comparison of a training. Its audio lies in the job's own
-- folder and never in the library. Without a step it was made without an adapter.
CREATE TABLE IF NOT EXISTS training_samples (
    id TEXT PRIMARY KEY,
    job_id TEXT NOT NULL REFERENCES training_jobs(id) ON DELETE CASCADE,
    prompt TEXT NOT NULL CHECK (prompt IN ('held_out','neutral')),
    step INTEGER,
    adapter TEXT,
    params TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('queued','running','done','error','cancelled')),
    error TEXT,
    file TEXT,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS training_samples_job ON training_samples(job_id);
