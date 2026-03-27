//! Server-side API functions for feed management.
//!
//! Each public function in this module corresponds to an operation the UI can
//! trigger.  They are the bridge between the HTTP/WASM boundary and the two
//! internal subsystems:
//!
//! - `crate::feed` — HTTP fetching, RSS/Atom parsing, HTML auto-discovery
//! - `db`          — SQLite persistence

use crate::db::DbError;
use crate::db::feed::{
    Feed, delete_feed, get_feed, insert_feed, list_feeds, move_feed_to_category, update_feed,
    update_feed_last_fetched,
};

use crate::feed::discover::discover_feed_url;
use crate::feed::fetch::{FetchedDocument, build_client, fetch_url};
use crate::feed::parse::parse_feed;
use crate::feed::{FeedError, ParsedFeed};

// ── Error type ────────────────────────────────────────────────────────────────

/// All errors that the feed API functions can return.
#[derive(Debug, thiserror::Error)]
pub enum FeedApiError {
    #[error("Feed pipeline error: {0}")]
    Pipeline(#[from] FeedError),

    #[error("Database error: {0}")]
    Database(#[from] DbError),

    #[error("Feed with URL '{0}' is already in your subscriptions")]
    AlreadySubscribed(String),
}

// ── Preview type ──────────────────────────────────────────────────────────────

/// Returned by [`preview_feed`] so the UI can show what it found before the
/// user confirms the subscription.
#[derive(Debug, Clone)]
pub struct FeedPreview {
    /// The resolved feed URL (may differ from what the user typed, e.g. after
    /// auto-discovery or redirect following).
    pub feed_url: String,
    /// Title extracted from the feed document.
    pub title: String,
    /// Number of articles found in the current document.
    pub article_count: usize,
}

// ── Pipeline helpers ──────────────────────────────────────────────────────────

/// Run the full discover → fetch → parse pipeline for `url`.
///
/// If the URL returns HTML, auto-discovery is attempted.  On success the
/// [`ParsedFeed`] and the final resolved feed URL are returned.
async fn resolve_and_parse(url: &str) -> Result<ParsedFeed, FeedApiError> {
    let client = build_client()?;

    // Step 1: fetch the URL as-is.
    let doc: FetchedDocument = fetch_url(&client, url).await?;

    let feed_url: String;
    let body: Vec<u8>;

    if doc.is_html() {
        // Step 2a: auto-discovery — the URL pointed at an HTML page.
        log::debug!("[feeds] URL returned HTML, attempting auto-discovery: {url}");

        let base = url::Url::parse(&doc.final_url)
            .map_err(|e| FeedError::InvalidUrl(doc.final_url.clone(), e.to_string()))?;

        let html = String::from_utf8_lossy(&doc.body);
        let discovered = discover_feed_url(&html, &base)?;

        log::info!("[feeds] auto-discovered feed URL: {discovered}");

        // Step 2b: fetch the discovered feed URL.
        let feed_doc = fetch_url(&client, discovered.as_str()).await?;
        feed_url = feed_doc.final_url.clone();
        body = feed_doc.body;
    } else {
        // Step 2a (alt): the URL already looks like a feed.
        feed_url = doc.final_url.clone();
        body = doc.body;
    }

    // Step 3: parse the raw bytes into a structured feed.
    let mut parsed = parse_feed(&body, &feed_url)?;
    // Ensure the url field reflects the final resolved URL.
    parsed.url = feed_url;

    Ok(parsed)
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Fetch `url`, parse it (with auto-discovery if needed), and return a
/// preview so the UI can show the user what they are about to subscribe to.
///
/// This does **not** persist anything to the database — call [`add_feed`] once
/// the user confirms.
pub async fn preview_feed(url: &str) -> Result<FeedPreview, FeedApiError> {
    let parsed = resolve_and_parse(url).await?;

    Ok(FeedPreview {
        feed_url: parsed.url.clone(),
        title: parsed.title.clone(),
        article_count: parsed.articles.len(),
    })
}

/// Subscribe to a feed: fetch, parse, persist the feed row, and bulk-insert
/// all articles found in the current document.
///
/// Returns the newly created [`Feed`] row.
///
/// # Errors
///
/// - [`FeedApiError::AlreadySubscribed`] if the (resolved) URL is already in
///   the database.
/// - [`FeedApiError::Pipeline`] for any fetch / parse / discovery failure.
/// - [`FeedApiError::Db`] for any database error.
pub async fn add_feed(
    pool: &sqlx::SqlitePool,
    url: &str,
    category_id: i64,
    title_override: Option<&str>,
) -> Result<Feed, FeedApiError> {
    let parsed = resolve_and_parse(url).await?;

    // Reject duplicates with a friendly error before hitting the DB constraint.
    if crate::db::feed::get_feed_by_url(pool, &parsed.url)
        .await
        .map_err(FeedApiError::Database)?
        .is_some()
    {
        return Err(FeedApiError::AlreadySubscribed(parsed.url));
    }

    // RFC 3339 timestamp without external dependencies — std SystemTime suffices.
    let now = {
        use std::time::{SystemTime, UNIX_EPOCH};
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        // Format as a minimal RFC 3339 UTC string: YYYY-MM-DDTHH:MM:SSZ
        let (y, mo, d, h, mi, s) = epoch_secs_to_parts(secs);
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
    };

    // Use the user-supplied title if provided, otherwise fall back to the feed's own title.
    let title = title_override
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or(&parsed.title);

    // Persist the feed row.
    let feed = insert_feed(pool, &parsed.url, title, category_id, &now).await?;

    // Bulk-insert all articles found in the current document.
    let mut inserted = 0usize;
    for article in &parsed.articles {
        match crate::db::article::upsert_article(
            pool,
            feed.id,
            &article.guid,
            &article.title,
            &article.link,
            article.content.as_deref(),
            article.author.as_deref(),
            article.published_at.as_deref(),
        )
        .await
        {
            Ok(Some(_)) => inserted += 1,
            Ok(None) => {} // duplicate — safe to ignore
            Err(e) => {
                // Log and continue rather than rolling back the feed row for a
                // single bad article.
                log::warn!("[feeds] failed to insert article '{}': {e}", article.guid);
            }
        }
    }

    log::info!(
        "[feeds] subscribed to '{}' ({}) — inserted {inserted}/{} articles",
        feed.title,
        feed.url,
        parsed.articles.len(),
    );

    Ok(feed)
}

/// Return all feed subscriptions, ordered by title.
pub async fn list(pool: &sqlx::SqlitePool) -> Result<Vec<Feed>, FeedApiError> {
    Ok(list_feeds(pool).await?)
}

/// Return a single feed by its primary key, or `None` if not found.
pub async fn get(pool: &sqlx::SqlitePool, id: i64) -> Result<Option<Feed>, FeedApiError> {
    Ok(get_feed(pool, id).await?)
}

/// Move a feed to a different category.
pub async fn move_to_category(
    pool: &sqlx::SqlitePool,
    feed_id: i64,
    category_id: i64,
) -> Result<Feed, FeedApiError> {
    Ok(move_feed_to_category(pool, feed_id, category_id).await?)
}

/// Update the title and category of a feed.
pub async fn update(
    pool: &sqlx::SqlitePool,
    feed_id: i64,
    title: &str,
    category_id: i64,
) -> Result<Feed, FeedApiError> {
    Ok(update_feed(pool, feed_id, title, category_id).await?)
}

/// Delete a feed and all of its articles.
pub async fn delete(pool: &sqlx::SqlitePool, feed_id: i64) -> Result<(), FeedApiError> {
    Ok(delete_feed(pool, feed_id).await?)
}

/// Re-fetch a feed's remote URL, parse any new articles, and update `last_fetched`.
///
/// Returns the number of *new* articles inserted (duplicates are silently skipped
/// via `INSERT OR IGNORE`).
pub async fn refresh_feed(pool: &sqlx::SqlitePool, feed_id: i64) -> Result<usize, FeedApiError> {
    let feed = get_feed(pool, feed_id)
        .await?
        .ok_or_else(|| FeedApiError::Database(DbError::NotFound(format!("Feed {feed_id} not found"))))?;

    let parsed = resolve_and_parse(&feed.url).await?;

    let now = {
        use std::time::{SystemTime, UNIX_EPOCH};
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let (y, mo, d, h, mi, s) = epoch_secs_to_parts(secs);
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
    };

    let mut new_count = 0usize;
    for article in &parsed.articles {
        match crate::db::article::upsert_article(
            pool,
            feed.id,
            &article.guid,
            &article.title,
            &article.link,
            article.content.as_deref(),
            article.author.as_deref(),
            article.published_at.as_deref(),
        )
        .await
        {
            Ok(Some(_)) => new_count += 1,
            Ok(None) => {}
            Err(e) => {
                log::warn!("[feeds] refresh: failed to insert article '{}': {e}", article.guid);
            }
        }
    }

    update_feed_last_fetched(pool, feed_id, &now).await?;

    log::info!(
        "[feeds] refreshed '{}' — {new_count} new article(s)",
        feed.title,
    );

    Ok(new_count)
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Convert Unix epoch seconds into (year, month, day, hour, minute, second).
/// This is a minimal implementation sufficient for producing RFC 3339 timestamps
/// without pulling in `chrono` or `time`.
fn epoch_secs_to_parts(secs: u64) -> (u64, u64, u64, u64, u64, u64) {
    let s = secs % 60;
    let mins = secs / 60;
    let mi = mins % 60;
    let hours = mins / 60;
    let h = hours % 24;
    let days = hours / 24;

    // Compute year from days since epoch (1970-01-01).
    let mut year = 1970u64;
    let mut remaining = days;
    loop {
        let days_in_year = if is_leap(year) { 366 } else { 365 };
        if remaining < days_in_year {
            break;
        }
        remaining -= days_in_year;
        year += 1;
    }

    let leap = is_leap(year);
    let month_days: [u64; 12] = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut month = 1u64;
    for &md in &month_days {
        if remaining < md {
            break;
        }
        remaining -= md;
        month += 1;
    }
    let day = remaining + 1;

    (year, month, day, h, mi, s)
}

fn is_leap(year: u64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}
