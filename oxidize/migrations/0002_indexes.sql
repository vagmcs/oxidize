-- Migration 0002: add composite indexes for common query patterns

-- Speeds up per-feed article list queries:
--   WHERE a.feed_id = ? ORDER BY a.published_at DESC, a.id DESC LIMIT ? OFFSET ?
-- SQLite can seek directly to the feed's rows already in published_at order,
-- avoiding a separate sort step.
CREATE INDEX IF NOT EXISTS articles_feed_id_published
    ON articles(feed_id, published_at DESC);
