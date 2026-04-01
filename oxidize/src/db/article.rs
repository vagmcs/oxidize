//! Article repository — CRUD and query operations for feed articles.

use sqlx::SqlitePool;

use crate::db::DbError;

/// Maximum number of bytes stored in the `content` column per article (512 KiB).
///
/// Content larger than this is silently truncated at a UTF-8 character boundary
/// before being written to the database, preventing unbounded DB growth from
/// feeds that embed large transcripts or raw HTML blobs.
const MAX_CONTENT_BYTES: usize = 512 * 1024;

/// Truncate `s` to at most `max_bytes` bytes, respecting UTF-8 character boundaries.
fn truncate_to_char_boundary(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

// ── Selection ─────────────────────────────────────────────────────────────────

/// Selects which articles to return from [`list_articles_for_selection`].
pub enum ArticleSelection {
    /// Every article across all feeds.
    All,
    /// Only pinned (starred) articles.
    Starred,
    /// All articles belonging to a specific feed.
    Feed(i64),
    /// All articles belonging to every feed in a category.
    Category(i64),
}

// ── Model ─────────────────────────────────────────────────────────────────────

/// A single article / entry fetched from a feed.
#[derive(Debug, Clone)]
pub struct Article {
    pub id: i64,
    /// Foreign key → `feeds.id`.
    pub feed_id: i64,
    /// The unique identifier from the feed (`<guid>` or `<id>`). Used for
    /// deduplication — no two articles in the database share the same guid.
    pub guid: String,
    pub title: String,
    pub link: String,
    pub content: Option<String>,
    pub author: Option<String>,
    /// RFC 3339 timestamp string, or `None` when the feed omitted a date.
    pub published_at: Option<String>,
    pub is_read: bool,
    pub is_pinned: bool,
}

// ── Internal row helper ───────────────────────────────────────────────────────

/// Raw row returned by SQLite — booleans are stored as integers.
struct ArticleRow {
    id: i64,
    feed_id: i64,
    guid: String,
    title: String,
    link: String,
    content: Option<String>,
    author: Option<String>,
    published_at: Option<String>,
    is_read: i64,
    is_pinned: i64,
}

impl From<ArticleRow> for Article {
    fn from(r: ArticleRow) -> Self {
        Article {
            id: r.id,
            feed_id: r.feed_id,
            guid: r.guid,
            title: r.title,
            link: r.link,
            content: r.content,
            author: r.author,
            published_at: r.published_at,
            is_read: r.is_read != 0,
            is_pinned: r.is_pinned != 0,
        }
    }
}

// ── Repository ────────────────────────────────────────────────────────────────

/// Insert a new article if its `guid` does not already exist in the database.
///
/// This is intentionally idempotent — calling it twice with the same `guid`
/// is a no-op rather than an error, which makes the feed-polling loop safe to
/// re-run without extra bookkeeping.
///
/// Returns the `id` of the newly inserted row, or `None` when the article was
/// already present.
pub async fn upsert_article(
    pool: &SqlitePool,
    feed_id: i64,
    guid: &str,
    title: &str,
    link: &str,
    content: Option<&str>,
    author: Option<&str>,
    published_at: Option<&str>,
) -> Result<Option<i64>, DbError> {
    let content = content.map(|s| truncate_to_char_boundary(s, MAX_CONTENT_BYTES));

    let result = sqlx::query(
        "INSERT INTO articles \
         (feed_id, guid, title, link, content, author, published_at, is_read, is_pinned) \
         SELECT ?, ?, ?, ?, ?, ?, ?, 0, 0 \
         WHERE NOT EXISTS (SELECT 1 FROM deleted_guids WHERE guid = ?) \
         ON CONFLICT(guid) DO UPDATE SET content = excluded.content \
         WHERE articles.content IS NULL",
    )
    .bind(feed_id)
    .bind(guid)
    .bind(title)
    .bind(link)
    .bind(content)
    .bind(author)
    .bind(published_at)
    .bind(guid)
    .execute(pool)
    .await
    .map_err(DbError::Sqlx)?;

    if result.rows_affected() == 0 {
        log::debug!("[article] skipped duplicate guid: {guid}");
        return Ok(None);
    }

    let id = result.last_insert_rowid();
    log::debug!("[article] inserted article {id} (guid: {guid})");
    Ok(Some(id))
}

/// Fetch all articles belonging to a feed, ordered newest-first.
pub async fn articles_for_feed(pool: &SqlitePool, feed_id: i64) -> Result<Vec<Article>, DbError> {
    let rows = sqlx::query_as::<
        _,
        (
            i64,
            i64,
            String,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            i64,
            i64,
        ),
    >(
        "SELECT id, feed_id, guid, title, link, content, author, published_at, is_read, is_pinned \
         FROM articles \
         WHERE feed_id = ? \
         ORDER BY published_at DESC, id DESC",
    )
    .bind(feed_id)
    .fetch_all(pool)
    .await
    .map_err(DbError::Sqlx)?;

    Ok(rows.into_iter().map(tuple_to_article).collect())
}

/// Fetch all unread articles across every feed, ordered newest-first.
pub async fn unread_articles(pool: &SqlitePool) -> Result<Vec<Article>, DbError> {
    let rows = sqlx::query_as::<
        _,
        (
            i64,
            i64,
            String,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            i64,
            i64,
        ),
    >(
        "SELECT id, feed_id, guid, title, link, content, author, published_at, is_read, is_pinned \
         FROM articles \
         WHERE is_read = 0 \
         ORDER BY published_at DESC, id DESC",
    )
    .fetch_all(pool)
    .await
    .map_err(DbError::Sqlx)?;

    Ok(rows.into_iter().map(tuple_to_article).collect())
}

/// Fetch all pinned articles across every feed, ordered newest-first.
pub async fn pinned_articles(pool: &SqlitePool) -> Result<Vec<Article>, DbError> {
    let rows = sqlx::query_as::<
        _,
        (
            i64,
            i64,
            String,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            i64,
            i64,
        ),
    >(
        "SELECT id, feed_id, guid, title, link, content, author, published_at, is_read, is_pinned \
         FROM articles \
         WHERE is_pinned = 1 \
         ORDER BY published_at DESC, id DESC",
    )
    .fetch_all(pool)
    .await
    .map_err(DbError::Sqlx)?;

    Ok(rows.into_iter().map(tuple_to_article).collect())
}

/// Fetch a single article by its primary key.
pub async fn get_article(pool: &SqlitePool, id: i64) -> Result<Option<Article>, DbError> {
    let row = sqlx::query_as::<
        _,
        (
            i64,
            i64,
            String,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            i64,
            i64,
        ),
    >(
        "SELECT id, feed_id, guid, title, link, content, author, published_at, is_read, is_pinned \
         FROM articles \
         WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(DbError::Sqlx)?;

    Ok(row.map(tuple_to_article))
}

/// Set `is_read` on an article.
pub async fn mark_article_read(pool: &SqlitePool, id: i64, is_read: bool) -> Result<(), DbError> {
    let affected = sqlx::query("UPDATE articles SET is_read = ? WHERE id = ?")
        .bind(is_read as i64)
        .bind(id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?
        .rows_affected();

    if affected == 0 {
        return Err(DbError::NotFound(format!("Article {id}")));
    }

    log::debug!("[article] marked article {id} is_read={is_read}");
    Ok(())
}

/// Set `is_pinned` on an article.
pub async fn mark_article_pinned(
    pool: &SqlitePool,
    id: i64,
    is_pinned: bool,
) -> Result<(), DbError> {
    let affected = sqlx::query("UPDATE articles SET is_pinned = ? WHERE id = ?")
        .bind(is_pinned as i64)
        .bind(id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?
        .rows_affected();

    if affected == 0 {
        return Err(DbError::NotFound(format!("Article {id}")));
    }

    log::debug!("[article] marked article {id} is_pinned={is_pinned}");
    Ok(())
}

/// Delete all articles belonging to a feed.
///
/// Because `articles.feed_id` has `ON DELETE CASCADE`, this also happens
/// automatically when a feed row is deleted. This function exists for cases
/// where you want to clear a feed's articles without removing the feed itself
/// (e.g. a "clear history" action).
pub async fn delete_articles_for_feed(pool: &SqlitePool, feed_id: i64) -> Result<u64, DbError> {
    let affected = sqlx::query("DELETE FROM articles WHERE feed_id = ?")
        .bind(feed_id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?
        .rows_affected();

    log::debug!("[article] deleted {affected} articles for feed {feed_id}");
    Ok(affected)
}

/// Delete read, unpinned articles published before `cutoff` (RFC 3339 string).
///
/// Deleted GUIDs are first copied to the `deleted_guids` tombstone table so
/// they are not re-inserted on the next feed refresh.  Both operations run
/// inside a single transaction.
///
/// Returns the number of articles deleted.
pub async fn purge_expired(pool: &SqlitePool, cutoff: &str) -> Result<u64, DbError> {
    let mut tx = pool.begin().await.map_err(DbError::Sqlx)?;

    sqlx::query(
        "INSERT OR IGNORE INTO deleted_guids (guid, deleted_at) \
         SELECT guid, ? FROM articles \
         WHERE is_read = 1 AND is_pinned = 0 \
           AND published_at IS NOT NULL \
           AND datetime(published_at) < datetime(?)",
    )
    .bind(cutoff)
    .bind(cutoff)
    .execute(&mut *tx)
    .await
    .map_err(DbError::Sqlx)?;

    let affected = sqlx::query(
        "DELETE FROM articles \
         WHERE is_read = 1 AND is_pinned = 0 \
           AND published_at IS NOT NULL \
           AND datetime(published_at) < datetime(?)",
    )
    .bind(cutoff)
    .execute(&mut *tx)
    .await
    .map_err(DbError::Sqlx)?
    .rows_affected();

    tx.commit().await.map_err(DbError::Sqlx)?;

    log::debug!("[article] purged {affected} expired articles (cutoff: {cutoff})");
    Ok(affected)
}

/// Count unread articles for a specific feed.
pub async fn unread_count_for_feed(pool: &SqlitePool, feed_id: i64) -> Result<i64, DbError> {
    let (count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM articles WHERE feed_id = ? AND is_read = 0")
            .bind(feed_id)
            .fetch_one(pool)
            .await
            .map_err(DbError::Sqlx)?;

    Ok(count)
}

/// Count unread articles for every feed in a category.
pub async fn unread_count_for_category(
    pool: &SqlitePool,
    category_id: i64,
) -> Result<i64, DbError> {
    let (count,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) \
         FROM articles a \
         JOIN feeds f ON a.feed_id = f.id \
         WHERE f.category_id = ? AND a.is_read = 0",
    )
    .bind(category_id)
    .fetch_one(pool)
    .await
    .map_err(DbError::Sqlx)?;

    Ok(count)
}

// ── Joined queries (articles + feed title) ────────────────────────────────────

/// An article row with the parent feed's title, returned by JOIN queries.
pub struct ArticleWithFeedTitle {
    pub id: i64,
    pub feed_id: i64,
    pub title: String,
    pub link: String,
    pub content: Option<String>,
    pub author: Option<String>,
    pub published_at: Option<String>,
    pub is_read: bool,
    pub is_pinned: bool,
    pub feed_title: String,
}

/// Raw row for the articles + feeds JOIN — booleans stored as i64.
#[derive(sqlx::FromRow)]
struct ArticleWithFeedTitleRow {
    id: i64,
    feed_id: i64,
    title: String,
    link: String,
    content: Option<String>,
    author: Option<String>,
    published_at: Option<String>,
    is_read: i64,
    is_pinned: i64,
    feed_title: String,
}

impl From<ArticleWithFeedTitleRow> for ArticleWithFeedTitle {
    fn from(r: ArticleWithFeedTitleRow) -> Self {
        ArticleWithFeedTitle {
            id: r.id,
            feed_id: r.feed_id,
            title: r.title,
            link: r.link,
            content: r.content,
            author: r.author,
            published_at: r.published_at,
            is_read: r.is_read != 0,
            is_pinned: r.is_pinned != 0,
            feed_title: r.feed_title,
        }
    }
}

const ARTICLE_FEED_JOIN_BASE: &str = "
    SELECT a.id, a.feed_id, a.title, a.link, a.content, a.author,
           a.published_at, a.is_read, a.is_pinned, f.title AS feed_title
    FROM   articles a
    JOIN   feeds f ON a.feed_id = f.id";

const ARTICLE_LIST_BASE: &str = "
    SELECT a.id, a.feed_id, a.title, a.link, a.author,
           a.published_at, a.is_read, a.is_pinned, f.title AS feed_title
    FROM   articles a
    JOIN   feeds f ON a.feed_id = f.id";

const ARTICLE_ORDER: &str = "ORDER BY a.published_at DESC, a.id DESC";

/// Raw row for list queries — same as [`ArticleWithFeedTitleRow`] but omits `content`.
#[derive(sqlx::FromRow)]
struct ArticleListRow {
    id: i64,
    feed_id: i64,
    title: String,
    link: String,
    author: Option<String>,
    published_at: Option<String>,
    is_read: i64,
    is_pinned: i64,
    feed_title: String,
}

impl From<ArticleListRow> for ArticleWithFeedTitle {
    fn from(r: ArticleListRow) -> Self {
        ArticleWithFeedTitle {
            id: r.id,
            feed_id: r.feed_id,
            title: r.title,
            link: r.link,
            content: None,
            author: r.author,
            published_at: r.published_at,
            is_read: r.is_read != 0,
            is_pinned: r.is_pinned != 0,
            feed_title: r.feed_title,
        }
    }
}

/// Fetch a single article by primary key, joined with its feed's title.
///
/// Returns `None` when no article with that `id` exists.
pub async fn get_article_with_feed_title(
    pool: &SqlitePool,
    id: i64,
) -> Result<Option<ArticleWithFeedTitle>, DbError> {
    let row = sqlx::query_as::<_, ArticleWithFeedTitleRow>(&format!(
        "{ARTICLE_FEED_JOIN_BASE} WHERE a.id = ?"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(DbError::Sqlx)?;

    Ok(row.map(ArticleWithFeedTitle::from))
}

/// Fetch articles matching `selection`, ordered newest-first, each joined
/// with its feed's title.
///
/// Results are paged: `limit` controls the page size and `offset` the
/// starting position.  The caller can detect the last page when the returned
/// slice is shorter than `limit`.
pub async fn list_articles_for_selection(
    pool: &SqlitePool,
    selection: ArticleSelection,
    offset: i64,
    limit: i64,
) -> Result<Vec<ArticleWithFeedTitle>, DbError> {
    let rows: Vec<ArticleListRow> = match selection {
        ArticleSelection::All => {
            sqlx::query_as(&format!(
                "{ARTICLE_LIST_BASE} {ARTICLE_ORDER} LIMIT ? OFFSET ?"
            ))
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await
            .map_err(DbError::Sqlx)?
        }
        ArticleSelection::Starred => {
            sqlx::query_as(&format!(
                "{ARTICLE_LIST_BASE} WHERE a.is_pinned = 1 {ARTICLE_ORDER} LIMIT ? OFFSET ?"
            ))
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await
            .map_err(DbError::Sqlx)?
        }
        ArticleSelection::Feed(feed_id) => {
            sqlx::query_as(&format!(
                "{ARTICLE_LIST_BASE} WHERE a.feed_id = ? {ARTICLE_ORDER} LIMIT ? OFFSET ?"
            ))
            .bind(feed_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await
            .map_err(DbError::Sqlx)?
        }
        ArticleSelection::Category(cat_id) => {
            sqlx::query_as(&format!(
                "{ARTICLE_LIST_BASE} WHERE f.category_id = ? {ARTICLE_ORDER} LIMIT ? OFFSET ?"
            ))
            .bind(cat_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await
            .map_err(DbError::Sqlx)?
        }
    };

    Ok(rows.into_iter().map(ArticleWithFeedTitle::from).collect())
}

/// Toggle `is_pinned` on an article and return the new value.
pub async fn toggle_pinned(pool: &SqlitePool, id: i64) -> Result<bool, DbError> {
    let current: i64 = sqlx::query_scalar("SELECT is_pinned FROM articles WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(DbError::Sqlx)?;

    let new_value = if current == 0 { 1i64 } else { 0i64 };

    sqlx::query("UPDATE articles SET is_pinned = ? WHERE id = ?")
        .bind(new_value)
        .bind(id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?;

    log::debug!("[article] toggled is_pinned={} for article {id}", new_value != 0);
    Ok(new_value != 0)
}

// ── Full-text search ──────────────────────────────────────────────────────────

/// A lightweight search hit returned by [`search_articles`].
#[derive(sqlx::FromRow)]
pub struct SearchResult {
    pub id: i64,
    pub title: String,
    pub feed_title: String,
    pub published_at: Option<String>,
}

/// Full-text search over article titles and content using the FTS5 index.
///
/// Each word in `query` is treated as a prefix match (e.g. "rust async" →
/// `"rust"* "async"*`). Returns up to `limit` results ordered by relevance.
pub async fn search_articles(
    pool: &SqlitePool,
    query: &str,
    limit: i64,
) -> Result<Vec<SearchResult>, DbError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(vec![]);
    }

    // Build an FTS5 query: wrap each token in quotes and add * for prefix matching.
    let fts_query: String = query
        .split_whitespace()
        .map(|w| format!("\"{}\"*", w.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" ");

    let rows: Vec<SearchResult> = sqlx::query_as(
        "SELECT a.id, a.title, f.title AS feed_title, a.published_at
         FROM   articles_fts
         JOIN   articles a ON a.id = articles_fts.rowid
         JOIN   feeds    f ON a.feed_id = f.id
         WHERE  articles_fts MATCH ?
         ORDER  BY bm25(articles_fts)
         LIMIT  ?",
    )
    .bind(fts_query)
    .bind(limit)
    .fetch_all(pool)
    .await
    .map_err(DbError::Sqlx)?;

    Ok(rows)
}

// ── Helpers ───────────────────────────────────────────────────────────────────

#[allow(clippy::type_complexity)]
fn tuple_to_article(
    (id, feed_id, guid, title, link, content, author, published_at, is_read, is_pinned): (
        i64,
        i64,
        String,
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        i64,
        i64,
    ),
) -> Article {
    Article {
        id,
        feed_id,
        guid,
        title,
        link,
        content,
        author,
        published_at,
        is_read: is_read != 0,
        is_pinned: is_pinned != 0,
    }
}
