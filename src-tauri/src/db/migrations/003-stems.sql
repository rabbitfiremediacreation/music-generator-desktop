CREATE TABLE IF NOT EXISTS stem_models (
    model TEXT NOT NULL,
    repository TEXT NOT NULL,
    revision TEXT NOT NULL,
    active INTEGER NOT NULL,
    installed_at TEXT NOT NULL,
    artifact TEXT NOT NULL,
    PRIMARY KEY (model, repository, revision)
);
CREATE UNIQUE INDEX IF NOT EXISTS stem_models_active ON stem_models(model) WHERE active=1;

CREATE TABLE IF NOT EXISTS stem_model_transfers (
    model TEXT PRIMARY KEY,
    repository TEXT NOT NULL,
    revision TEXT NOT NULL,
    artifact TEXT NOT NULL,
    error TEXT
);

CREATE TABLE IF NOT EXISTS stem_sources (
    id TEXT PRIMARY KEY,
    song_id TEXT,
    data TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS stem_sources_song ON stem_sources(song_id);

CREATE TABLE IF NOT EXISTS stem_jobs (
    id TEXT PRIMARY KEY,
    source_id TEXT NOT NULL REFERENCES stem_sources(id),
    request TEXT NOT NULL,
    status TEXT NOT NULL,
    phase TEXT NOT NULL,
    error TEXT,
    created_at TEXT NOT NULL,
    finished_at TEXT,
    result TEXT
);
CREATE INDEX IF NOT EXISTS stem_jobs_queue ON stem_jobs(status, created_at);
CREATE INDEX IF NOT EXISTS stem_jobs_source ON stem_jobs(source_id);

CREATE TABLE IF NOT EXISTS stem_mixes (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES stem_jobs(id),
    name TEXT NOT NULL,
    data TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS stem_mixes_project ON stem_mixes(project_id, updated_at);

CREATE TABLE IF NOT EXISTS stem_exports (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES stem_jobs(id),
    request TEXT NOT NULL,
    status TEXT NOT NULL,
    progress INTEGER NOT NULL DEFAULT 0,
    error TEXT,
    created_at TEXT NOT NULL,
    finished_at TEXT,
    result TEXT
);
CREATE INDEX IF NOT EXISTS stem_exports_queue ON stem_exports(status, created_at);

CREATE TABLE IF NOT EXISTS stem_layers (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES stem_jobs(id),
    source_id TEXT NOT NULL REFERENCES stem_sources(id),
    created_at TEXT NOT NULL,
    generated_name TEXT
);
