-- Migration 0001: init
-- Creates the three core tables: categories, feeds, and articles.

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
    last_fetched TEXT    NOT NULL  -- RFC 3339 timestamp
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
