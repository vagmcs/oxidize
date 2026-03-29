-- Migration 0002: FTS5 full-text search index for articles.
--
-- Creates a content-table FTS5 virtual index backed by the articles table, plus
-- triggers to keep the index in sync on INSERT / UPDATE / DELETE.

CREATE VIRTUAL TABLE IF NOT EXISTS articles_fts USING fts5(
    title,
    content,
    content='articles',
    content_rowid='id'
);

-- Populate the index from all existing rows.
INSERT INTO articles_fts(articles_fts) VALUES ('rebuild');

-- ── Sync triggers ──────────────────────────────────────────────────────────────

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
