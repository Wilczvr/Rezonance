CREATE TABLE IF NOT EXISTS schema_version (
    version INTEGER PRIMARY KEY
);
INSERT OR IGNORE INTO schema_version(version) VALUES(3);

CREATE TABLE IF NOT EXISTS local_profile (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    data TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS items (
    canonical_id TEXT PRIMARY KEY,
    media_type TEXT NOT NULL CHECK(media_type IN ('movies', 'series', 'music')),
    source TEXT NOT NULL,
    external_id TEXT NOT NULL,
    title TEXT NOT NULL,
    original_title TEXT,
    year INTEGER NOT NULL DEFAULT 0,
    duration INTEGER NOT NULL DEFAULT 0,
    creator TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    image TEXT NOT NULL DEFAULT 'logo.png',
    schema_version TEXT NOT NULL DEFAULT '1.0.0',
    fetched_at TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS item_features (
    canonical_id TEXT NOT NULL REFERENCES items(canonical_id) ON DELETE CASCADE,
    feature_type TEXT NOT NULL,
    feature_key TEXT NOT NULL,
    weight REAL NOT NULL DEFAULT 1.0,
    meta TEXT,
    PRIMARY KEY (canonical_id, feature_type, feature_key)
);

CREATE INDEX IF NOT EXISTS item_features_type_key_idx ON item_features(feature_type, feature_key);
