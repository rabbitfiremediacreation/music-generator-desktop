-- The loss of the recordings a training does not learn from, at each saved step and at step 0,
-- which is the model without the adapter.
CREATE TABLE IF NOT EXISTS training_held_out (
    job_id TEXT NOT NULL REFERENCES training_jobs(id) ON DELETE CASCADE,
    step INTEGER NOT NULL,
    loss REAL NOT NULL,
    PRIMARY KEY (job_id, step)
);
