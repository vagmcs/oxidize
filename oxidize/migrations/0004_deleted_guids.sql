-- Migration 0004: deleted_guids tombstone table
-- Tracks GUIDs of articles deleted by the retention policy so they are not
-- re-inserted on the next feed refresh.

CREATE TABLE IF NOT EXISTS deleted_guids (
    guid       TEXT NOT NULL PRIMARY KEY,
    deleted_at TEXT NOT NULL  -- RFC 3339 timestamp of when the article was purged
);
