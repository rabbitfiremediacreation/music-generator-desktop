CREATE TABLE IF NOT EXISTS model_runs (
    id INTEGER PRIMARY KEY,
    provider TEXT NOT NULL,
    synthesis TEXT NOT NULL,
    language TEXT NOT NULL,
    app_version TEXT NOT NULL,
    gpu TEXT NOT NULL,
    ram_bytes INTEGER NOT NULL,
    duration_seconds REAL,
    steps INTEGER,
    lora INTEGER NOT NULL,
    outcome TEXT NOT NULL CHECK (outcome IN ('started','completed','out_of_memory','timeout','failed','cancelled','interrupted')),
    backend TEXT,
    phase TEXT,
    render_seconds REAL
);
