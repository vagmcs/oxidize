//! Article repository — CRUD and query operations for feed articles.

use sqlx::SqlitePool;

use crate::db::DbError;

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
    let result = sqlx::query(
        "INSERT OR IGNORE INTO articles \
         (feed_id, guid, title, link, content, author, published_at, is_read, is_pinned) \
         VALUES (?, ?, ?, ?, ?, ?, ?, 0, 0)",
    )
    .bind(feed_id)
    .bind(guid)
    .bind(title)
    .bind(link)
    .bind(content)
    .bind(author)
    .bind(published_at)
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
