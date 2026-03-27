//! Feed subscription repository.

use sqlx::SqlitePool;

use crate::db::DbError;

// ── Row type ──────────────────────────────────────────────────────────────────

/// A feed subscription row as stored in the `feeds` table.
#[derive(Debug, Clone)]
pub struct Feed {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub category_id: i64,
    /// RFC 3339 timestamp string.
    pub last_fetched: String,
    /// Error message from the most recent failed refresh, or `None` when the
    /// last refresh succeeded (or the feed has never been refreshed).
    pub last_error: Option<String>,
}

// ── Queries ───────────────────────────────────────────────────────────────────

/// Return every feed, ordered by title.
pub async fn list_feeds(pool: &SqlitePool) -> Result<Vec<Feed>, DbError> {
    let rows = sqlx::query(
        "SELECT id, url, title, category_id, last_fetched, last_error FROM feeds ORDER BY title ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(DbError::Sqlx)?;

    rows.iter().map(row_to_feed).collect()
}

/// Return every feed with its unread article count, ordered by title.
///
/// Uses a single LEFT JOIN so the result is fetched in one query.
pub async fn list_feeds_with_unread(pool: &SqlitePool) -> Result<Vec<(Feed, i64)>, DbError> {
    use sqlx::Row;

    let rows = sqlx::query(
        "SELECT f.id, f.url, f.title, f.category_id, f.last_fetched, f.last_error, \
         COUNT(CASE WHEN a.is_read = 0 THEN 1 END) AS unread_count \
         FROM feeds f \
         LEFT JOIN articles a ON a.feed_id = f.id \
         GROUP BY f.id \
         ORDER BY f.title ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(DbError::Sqlx)?;

    rows.iter()
        .map(|row| {
            let feed = row_to_feed(row)?;
            let count: i64 = row.try_get("unread_count").map_err(DbError::Sqlx)?;
            Ok((feed, count))
        })
        .collect()
}

/// Return all feeds belonging to a specific category.
pub async fn list_feeds_by_category(
    pool: &SqlitePool,
    category_id: i64,
) -> Result<Vec<Feed>, DbError> {
    let rows = sqlx::query(
        "SELECT id, url, title, category_id, last_fetched, last_error \
         FROM feeds WHERE category_id = ? ORDER BY title ASC",
    )
    .bind(category_id)
    .fetch_all(pool)
    .await
    .map_err(DbError::Sqlx)?;

    rows.iter().map(row_to_feed).collect()
}

/// Look up a single feed by its primary key.
pub async fn get_feed(pool: &SqlitePool, id: i64) -> Result<Option<Feed>, DbError> {
    let row =
        sqlx::query("SELECT id, url, title, category_id, last_fetched, last_error FROM feeds WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(DbError::Sqlx)?;

    row.as_ref().map(row_to_feed).transpose()
}

/// Look up a single feed by its URL.
pub async fn get_feed_by_url(pool: &SqlitePool, url: &str) -> Result<Option<Feed>, DbError> {
    let row =
        sqlx::query("SELECT id, url, title, category_id, last_fetched, last_error FROM feeds WHERE url = ?")
            .bind(url)
            .fetch_optional(pool)
            .await
            .map_err(DbError::Sqlx)?;

    row.as_ref().map(row_to_feed).transpose()
}

/// Insert a new feed and return the newly created row.
///
/// # Errors
///
/// - [`DbError::NotFound`] if `category_id` does not refer to an existing category.
/// - [`DbError::Duplicate`] if a feed with the same URL already exists.
/// - [`DbError::Sqlx`] for any other database error.
pub async fn insert_feed(
    pool: &SqlitePool,
    url: &str,
    title: &str,
    category_id: i64,
    last_fetched: &str,
) -> Result<Feed, DbError> {
    // Verify the category exists before inserting.
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM categories WHERE id = ?")
        .bind(category_id)
        .fetch_one(pool)
        .await
        .map_err(DbError::Sqlx)?;

    if count == 0 {
        return Err(DbError::NotFound(format!(
            "Category {category_id} not found"
        )));
    }

    let id = sqlx::query(
        "INSERT INTO feeds (url, title, category_id, last_fetched) VALUES (?, ?, ?, ?)",
    )
    .bind(url)
    .bind(title)
    .bind(category_id)
    .bind(last_fetched)
    .execute(pool)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(ref db_err) = e {
            if db_err.is_unique_violation() {
                return DbError::Duplicate(format!("Feed with URL '{url}' already exists"));
            }
        }
        DbError::Sqlx(e)
    })?
    .last_insert_rowid();

    get_feed(pool, id)
        .await?
        .ok_or_else(|| DbError::NotFound(format!("Feed {id} not found after insert")))
}

/// Move a feed to a different category.
///
/// # Errors
///
/// - [`DbError::NotFound`] if the feed or the target category does not exist.
pub async fn move_feed_to_category(
    pool: &SqlitePool,
    feed_id: i64,
    category_id: i64,
) -> Result<Feed, DbError> {
    get_feed(pool, feed_id)
        .await?
        .ok_or_else(|| DbError::NotFound(format!("Feed {feed_id} not found")))?;

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM categories WHERE id = ?")
        .bind(category_id)
        .fetch_one(pool)
        .await
        .map_err(DbError::Sqlx)?;

    if count == 0 {
        return Err(DbError::NotFound(format!(
            "Category {category_id} not found"
        )));
    }

    sqlx::query("UPDATE feeds SET category_id = ? WHERE id = ?")
        .bind(category_id)
        .bind(feed_id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?;

    get_feed(pool, feed_id)
        .await?
        .ok_or_else(|| DbError::NotFound(format!("Feed {feed_id} not found after update")))
}

/// Update the title and category of a feed.
///
/// # Errors
///
/// - [`DbError::NotFound`] if the feed or the target category does not exist.
pub async fn update_feed(
    pool: &SqlitePool,
    feed_id: i64,
    title: &str,
    category_id: i64,
) -> Result<Feed, DbError> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM categories WHERE id = ?")
        .bind(category_id)
        .fetch_one(pool)
        .await
        .map_err(DbError::Sqlx)?;

    if count == 0 {
        return Err(DbError::NotFound(format!("Category {category_id} not found")));
    }

    let rows = sqlx::query("UPDATE feeds SET title = ?, category_id = ? WHERE id = ?")
        .bind(title)
        .bind(category_id)
        .bind(feed_id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?
        .rows_affected();

    if rows == 0 {
        return Err(DbError::NotFound(format!("Feed {feed_id} not found")));
    }

    get_feed(pool, feed_id)
        .await?
        .ok_or_else(|| DbError::NotFound(format!("Feed {feed_id} not found after update")))
}

/// Update the `last_fetched` timestamp on a feed after a successful poll.
///
/// Also clears `last_error` — a successful refresh resets the error state.
pub async fn update_feed_last_fetched(
    pool: &SqlitePool,
    feed_id: i64,
    now: &str,
) -> Result<(), DbError> {
    let rows =
        sqlx::query("UPDATE feeds SET last_fetched = ?, last_error = NULL WHERE id = ?")
            .bind(now)
            .bind(feed_id)
            .execute(pool)
            .await
            .map_err(DbError::Sqlx)?
            .rows_affected();

    if rows == 0 {
        return Err(DbError::NotFound(format!("Feed {feed_id} not found")));
    }

    Ok(())
}

/// Persist the error message from a failed refresh attempt.
///
/// Cleared automatically by [`update_feed_last_fetched`] on the next
/// successful poll.  While set, the feed will be skipped by bulk refresh.
pub async fn set_feed_error(
    pool: &SqlitePool,
    feed_id: i64,
    error: &str,
) -> Result<(), DbError> {
    sqlx::query("UPDATE feeds SET last_error = ? WHERE id = ?")
        .bind(error)
        .bind(feed_id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?;

    Ok(())
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn row_to_feed(row: &sqlx::sqlite::SqliteRow) -> Result<Feed, DbError> {
    use sqlx::Row;
    Ok(Feed {
        id: row.try_get("id")?,
        url: row.try_get("url")?,
        title: row.try_get("title")?,
        category_id: row.try_get("category_id")?,
        last_fetched: row.try_get("last_fetched")?,
        last_error: row.try_get("last_error")?,
    })
}

/// Delete a feed and all of its articles (cascade is handled by the schema's
/// `ON DELETE CASCADE` on the `articles` table).
pub async fn delete_feed(pool: &SqlitePool, feed_id: i64) -> Result<(), DbError> {
    let rows = sqlx::query("DELETE FROM feeds WHERE id = ?")
        .bind(feed_id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?
        .rows_affected();

    if rows == 0 {
        return Err(DbError::NotFound(format!("Feed {feed_id} not found")));
    }

    Ok(())
}
