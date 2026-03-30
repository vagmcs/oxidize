-- Migration 0001: init

PRAGMA foreign_keys = ON;

-- ── categories ────────────────────────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS categories (
    id   INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT    NOT NULL UNIQUE CHECK (name <> '')
);

-- ── feeds ─────────────────────────────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS feeds (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    url          TEXT    NOT NULL UNIQUE CHECK (url <> ''),
    title        TEXT    NOT NULL,
    category_id  INTEGER NOT NULL REFERENCES categories(id),
    last_fetched TEXT    NOT NULL,  -- RFC 3339 timestamp
    last_error   TEXT               -- NULL = last refresh succeeded; TEXT = error message
);

CREATE INDEX IF NOT EXISTS feeds_category_id ON feeds(category_id);

-- ── articles ──────────────────────────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS articles (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    feed_id      INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    guid         TEXT    NOT NULL UNIQUE,
    title        TEXT    NOT NULL,
    link         TEXT    NOT NULL,
    content      TEXT,
    author       TEXT,
    published_at TEXT,   -- RFC 3339 timestamp, nullable
    is_read      INTEGER NOT NULL DEFAULT 0 CHECK (is_read   IN (0, 1)),
    is_pinned    INTEGER NOT NULL DEFAULT 0 CHECK (is_pinned IN (0, 1))
);

CREATE INDEX IF NOT EXISTS articles_feed_id      ON articles(feed_id);
CREATE INDEX IF NOT EXISTS articles_is_read      ON articles(is_read);
CREATE INDEX IF NOT EXISTS articles_is_pinned    ON articles(is_pinned);
CREATE INDEX IF NOT EXISTS articles_published_at ON articles(published_at);

-- ── articles FTS5 index ───────────────────────────────────────────────────────

CREATE VIRTUAL TABLE IF NOT EXISTS articles_fts USING fts5(
    title,
    content,
    content='articles',
    content_rowid='id'
);

CREATE TRIGGER IF NOT EXISTS articles_ai AFTER INSERT ON articles BEGIN
    INSERT INTO articles_fts(rowid, title, content)
    VALUES (new.id, new.title, coalesce(new.content, ''));
END;

CREATE TRIGGER IF NOT EXISTS articles_ad AFTER DELETE ON articles BEGIN
    INSERT INTO articles_fts(articles_fts, rowid, title, content)
    VALUES ('delete', old.id, old.title, coalesce(old.content, ''));
END;

CREATE TRIGGER IF NOT EXISTS articles_au AFTER UPDATE ON articles BEGIN
    INSERT INTO articles_fts(articles_fts, rowid, title, content)
    VALUES ('delete', old.id, old.title, coalesce(old.content, ''));
    INSERT INTO articles_fts(rowid, title, content)
    VALUES (new.id, new.title, coalesce(new.content, ''));
END;

-- ── deleted_guids ─────────────────────────────────────────────────────────────
-- Tombstone table: tracks GUIDs purged by the retention policy so they are not
-- re-inserted on the next feed refresh.

CREATE TABLE IF NOT EXISTS deleted_guids (
    guid       TEXT NOT NULL PRIMARY KEY,
    deleted_at TEXT NOT NULL  -- RFC 3339 timestamp of when the article was purged
);

-- ── settings ──────────────────────────────────────────────────────────────────
-- Single-row table (id = 1) that persists all user preferences.
-- theme: NULL = follow OS, 'light', 'dark'

CREATE TABLE IF NOT EXISTS settings (
    id        INTEGER PRIMARY KEY CHECK (id = 1),
    font      TEXT    NOT NULL DEFAULT 'Nunito',
    retention TEXT    NOT NULL DEFAULT 'Weekly',
    show_read INTEGER NOT NULL DEFAULT 0 CHECK (show_read IN (0, 1)),
    theme     TEXT,            -- NULL | 'light' | 'dark'
    title     TEXT    NOT NULL DEFAULT 'Oxidize'
);

-- Seed the single settings row; ignored if it already exists.
INSERT OR IGNORE INTO settings (id) VALUES (1);
