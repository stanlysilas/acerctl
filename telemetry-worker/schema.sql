CREATE TABLE IF NOT EXISTS installation_ids (
  id_hash TEXT PRIMARY KEY NOT NULL
    CHECK (length(id_hash) = 64 AND id_hash NOT GLOB '*[^a-f0-9]*')
) WITHOUT ROWID;
