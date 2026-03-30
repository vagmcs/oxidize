#![allow(non_snake_case)]

//! Dioxus `#[server]` functions — the HTTP boundary between the browser WASM
//! bundle and the server-side Rust code.
//!
//! Each function here is compiled **twice** by `dx`:
//!
//! - On the **server** (feature = "server"): the real implementation runs,
//!   talking to the database and the feed pipeline.
//! - On the **WASM client** (feature = "web"): only a thin RPC stub is
//!   generated that serialises the arguments, POSTs them to the server, and
//!   deserialises the response.
//!
//! Because of this dual compilation, every argument and return type must
//! implement `Serialize + DeserializeOwned`.
//!
//! # Important: no server-only helpers outside #[server] bodies
//!
//! The `#[server]` macro gates the function body with `#[cfg(feature = "server")]`
//! and generates a client stub with `#[cfg(not(feature = "server"))]`.  Any
//! helper function referenced from inside a `#[server]` body must therefore
//! also be inside that body (or be universally available).  Helper functions
//! guarded by `#[cfg(feature = "server")]` or `#[cfg(not(target_arch = "wasm32"))]`
//! at module level break the WASM build because the macro expansion still
//! resolves identifiers before applying the cfg.  The solution is to inline
//! all server-only logic directly inside the `#[server]` body.
//!
//! # Boilerplate macros
//!
//! `extract_pool!` and `extract_client!` encapsulate the repeated Axum
//! Extension extraction pattern.  They expand to a block expression that
//! resolves and unwraps the value, returning a `ServerFnError` on failure.
//! Because they only expand inside `#[server]` bodies (which are already
//! gated to the server build), they can safely reference server-only types.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────────────────────────────────────
// Boilerplate-reduction macros
// ─────────────────────────────────────────────────────────────────────────────

/// Extract `sqlx::SqlitePool` from the Axum `Extension` layer.
///
/// Expands to a block expression that evaluates to the `SqlitePool`.
/// Returns a `ServerFnError` if the extension is not present.
macro_rules! extract_pool {
    () => {{
        use axum::Extension;
        use dioxus_fullstack_core::FullstackContext;
        FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
            .await
            .map(|ext| ext.0)
            .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?
    }};
}

/// Extract the shared `reqwest::Client` from the Axum `Extension` layer.
///
/// Expands to a block expression that evaluates to the `reqwest::Client`.
/// Returns a `ServerFnError` if the extension is not present.
macro_rules! extract_client {
    () => {{
        use axum::Extension;
        use dioxus_fullstack_core::FullstackContext;
        FullstackContext::extract::<Extension<reqwest::Client>, _>()
            .await
            .map(|ext| ext.0)
            .map_err(|e| ServerFnError::new(format!("Failed to extract HTTP client: {e}")))?
    }};
}

// ─────────────────────────────────────────────────────────────────────────────
// Shared data-transfer types
//
// These mirror the DB row types (`db::category::Category`, `db::feed::Feed`)
// but are plain serialisable structs that cross the WASM boundary safely.
// ─────────────────────────────────────────────────────────────────────────────

/// A category as seen by the frontend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CategoryDto {
    pub id: i64,
    pub name: String,
}

/// A feed subscription as seen by the frontend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeedDto {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub category_id: i64,
    pub last_fetched: String,
    pub unread_count: i64,
    /// `Some(msg)` when the last refresh attempt failed; `None` on success.
    pub last_error: Option<String>,
}

/// An article as seen by the frontend — includes precomputed display fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArticleDto {
    pub id: i64,
    pub feed_id: i64,
    pub title: String,
    pub link: String,
    pub content: Option<String>,
    pub author: Option<String>,
    pub published_at: Option<String>,
    pub is_read: bool,
    pub is_pinned: bool,
    /// Feed title from a JOIN with the feeds table (shown in ArticleCard).
    pub feed_title: String,
    /// Human-readable relative age, e.g. "2h ago", "Jan 12". Computed server-side.
    pub age: String,
}

/// A single search hit, returned by [`search_articles`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchResultDto {
    pub id: i64,
    pub title: String,
    pub feed_title: String,
    pub age: String,
}

/// Persisted user preferences, transferred across the WASM boundary as plain strings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingsDto {
    pub font: String,
    pub retention: String,
    pub show_read: bool,
    /// `None` = follow OS; `"light"` / `"dark"` = explicit override.
    pub theme: Option<String>,
    pub title: String,
}

/// The result of an `add_feed` call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AddFeedResult {
    /// Feed was successfully added.
    Added { feed: FeedDto, article_count: usize },
    /// The feed URL is already in the user's subscriptions.
    AlreadySubscribed,
}

// ─────────────────────────────────────────────────────────────────────────────
// list_categories
// ─────────────────────────────────────────────────────────────────────────────

/// Return every category, sorted alphabetically, so the UI can populate the
/// category picker in the Add Feed modal and the sidebar.
#[server]
pub async fn list_categories() -> Result<Vec<CategoryDto>, ServerFnError> {
    use crate::api::categories::list_categories as db_list;

    let pool = extract_pool!();

    let cats = db_list(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(cats
        .into_iter()
        .map(|c| CategoryDto {
            id: c.id,
            name: c.name,
        })
        .collect())
}

// ─────────────────────────────────────────────────────────────────────────────
// rename_category
// ─────────────────────────────────────────────────────────────────────────────

/// Rename an existing category.
#[server]
pub async fn rename_category(id: i64, name: String) -> Result<CategoryDto, ServerFnError> {
    use crate::api::categories::rename_category as db_rename;

    let pool = extract_pool!();

    let cat = db_rename(&pool, id, &name)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(CategoryDto {
        id: cat.id,
        name: cat.name,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// delete_category
// ─────────────────────────────────────────────────────────────────────────────

/// Delete a category. Fails if the category still has feeds assigned to it.
#[server]
pub async fn delete_category(id: i64) -> Result<(), ServerFnError> {
    use crate::api::categories::delete_category as db_delete;

    let pool = extract_pool!();

    db_delete(&pool, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ─────────────────────────────────────────────────────────────────────────────
// create_category
// ─────────────────────────────────────────────────────────────────────────────

/// Create a new category with the given name and return it.
///
/// Used by the Add Feed modal's "New category" flow before subscribing to a
/// feed.
#[server]
pub async fn create_category(name: String) -> Result<CategoryDto, ServerFnError> {
    use crate::api::categories::create_category as db_create;

    let pool = extract_pool!();

    let cat = db_create(&pool, &name)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(CategoryDto {
        id: cat.id,
        name: cat.name,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// list_feeds
// ─────────────────────────────────────────────────────────────────────────────

/// Return every feed subscription, ordered by title.
///
/// The sidebar calls this to populate the feeds tree.
#[server]
pub async fn list_feeds() -> Result<Vec<FeedDto>, ServerFnError> {
    use crate::db::feed::list_feeds_with_unread;

    let pool = extract_pool!();

    let feeds = list_feeds_with_unread(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(feeds
        .into_iter()
        .map(|(f, unread_count)| FeedDto {
            id: f.id,
            url: f.url,
            title: f.title,
            category_id: f.category_id,
            last_fetched: f.last_fetched,
            unread_count,
            last_error: f.last_error,
        })
        .collect())
}

// ─────────────────────────────────────────────────────────────────────────────
// add_feed
// ─────────────────────────────────────────────────────────────────────────────

/// Fetch, parse and persist a new feed subscription.
///
/// If `new_category_name` is `Some` (and non-blank), a new category is created
/// first and the feed is placed in it.  Otherwise `category_id` must refer to
/// an existing category.
///
/// Returns the newly created [`FeedDto`] and the number of articles imported
/// from the initial fetch.
#[server]
pub async fn add_feed(
    url: String,
    title: Option<String>,
    category_id: Option<i64>,
    new_category_name: Option<String>,
) -> Result<AddFeedResult, ServerFnError> {
    use crate::api::categories::create_category as db_create_cat;
    use crate::api::feeds::add_feed as db_add_feed;

    let pool = extract_pool!();
    let client = extract_client!();

    // Check for an exact-URL duplicate before fetching — this way a feed that
    // is temporarily unreachable still produces a meaningful error rather than
    // a generic network error.
    if crate::db::feed::get_feed_by_url(&pool, &url)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .is_some()
    {
        return Ok(AddFeedResult::AlreadySubscribed);
    }

    // Validate the feed URL before touching the database.
    crate::api::feeds::preview_feed(&client, &url)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    // Resolve (or create) the target category.
    let resolved_category_id: i64 = match new_category_name {
        Some(ref name) if !name.trim().is_empty() => {
            let cat = db_create_cat(&pool, name.trim())
                .await
                .map_err(|e| ServerFnError::new(e.to_string()))?;
            cat.id
        }
        _ => category_id.ok_or_else(|| {
            ServerFnError::new("Either category_id or new_category_name must be provided")
        })?,
    };

    // Run the full discover → fetch → parse → persist pipeline.
    let feed = match db_add_feed(&client, &pool, &url, resolved_category_id, title.as_deref()).await {
        Ok(f) => f,
        Err(e) => {
            use crate::api::feeds::FeedApiError;
            return match e {
                // Race condition: another request added the feed between our
                // duplicate check above and the insert — treat it the same way.
                FeedApiError::AlreadySubscribed(_) => Ok(AddFeedResult::AlreadySubscribed),
                _ => Err(ServerFnError::new(e.to_string())),
            };
        }
    };

    // Query the article count for this feed so the UI can report how many
    // articles were imported on the first fetch.
    let article_count: i64 = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM articles WHERE feed_id = ?")
        .bind(feed.id)
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    Ok(AddFeedResult::Added {
        feed: FeedDto {
            id: feed.id,
            url: feed.url,
            title: feed.title,
            category_id: feed.category_id,
            last_fetched: feed.last_fetched,
            unread_count: article_count,
            last_error: feed.last_error,
        },
        article_count: article_count as usize,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// update_feed
// ─────────────────────────────────────────────────────────────────────────────

/// Update the title and category of an existing feed subscription.
#[server]
pub async fn update_feed(
    feed_id: i64,
    title: String,
    category_id: i64,
) -> Result<FeedDto, ServerFnError> {
    use crate::api::feeds::update as db_update;

    let pool = extract_pool!();

    let feed = db_update(&pool, feed_id, &title, category_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(FeedDto {
        id: feed.id,
        url: feed.url,
        title: feed.title,
        category_id: feed.category_id,
        last_fetched: feed.last_fetched,
        unread_count: 0,
        last_error: feed.last_error,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// delete_feed
// ─────────────────────────────────────────────────────────────────────────────

/// Delete a feed and all its articles.
#[server]
pub async fn delete_feed(feed_id: i64) -> Result<(), ServerFnError> {
    use crate::api::feeds::delete as db_delete;

    let pool = extract_pool!();

    db_delete(&pool, feed_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ─────────────────────────────────────────────────────────────────────────────
// refresh_feed
// ─────────────────────────────────────────────────────────────────────────────

/// Re-fetch a single feed's remote URL, insert any new articles, and update
/// its `last_fetched` timestamp.
///
/// Returns the number of newly inserted articles.
#[server]
pub async fn refresh_feed(feed_id: i64) -> Result<usize, ServerFnError> {
    use crate::api::feeds::refresh_feed as api_refresh;

    let pool = extract_pool!();
    let client = extract_client!();

    api_refresh(&client, &pool, feed_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ─────────────────────────────────────────────────────────────────────────────
// refresh_all_feeds
// ─────────────────────────────────────────────────────────────────────────────

/// Re-fetch every subscribed feed that has not previously errored and insert
/// any new articles.
///
/// Feeds whose last refresh failed (i.e. `last_error IS NOT NULL`) are
/// skipped — use [`refresh_feed`] to manually retry an individual broken feed,
/// which will clear the error state on success.
///
/// Up to `REFRESH_CONCURRENCY` feeds are refreshed in parallel; a semaphore
/// keeps the total number of in-flight HTTP requests bounded.
///
/// Returns the total number of newly inserted articles across all feeds.
#[server]
pub async fn refresh_all_feeds() -> Result<usize, ServerFnError> {
    use std::sync::Arc;

    use crate::api::feeds::refresh_feed as api_refresh;
    use crate::db::feed::list_feeds;
    use tokio::sync::Semaphore;
    use tokio::task::JoinSet;

    const REFRESH_CONCURRENCY: usize = 8;

    let pool = extract_pool!();
    let client = extract_client!();

    let settings = crate::db::settings::get(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let retention_days: Option<u64> = match settings.retention.as_str() {
        "Daily" => Some(1),
        "Weekly" => Some(7),
        "Monthly" => Some(30),
        _ => None,
    };

    if let Some(days) = retention_days {
        let cutoff = crate::util::time::cutoff_rfc3339(days);
        if let Err(e) = crate::db::article::purge_expired(&pool, &cutoff).await {
            log::warn!("[retention] purge failed: {e}");
        }
    }

    let feeds = list_feeds(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let semaphore = Arc::new(Semaphore::new(REFRESH_CONCURRENCY));
    let mut join_set: JoinSet<(String, Result<usize, _>)> = JoinSet::new();

    for feed in feeds {
        if feed.last_error.is_some() {
            log::debug!(
                "[refresh_all] skipping '{}' — previous error: {}",
                feed.title,
                feed.last_error.as_deref().unwrap_or("")
            );
            continue;
        }

        let client = client.clone();
        let pool = pool.clone();
        let sem = semaphore.clone();
        let feed_title = feed.title.clone();

        join_set.spawn(async move {
            let _permit = sem.acquire_owned().await.unwrap();
            let result = api_refresh(&client, &pool, feed.id).await;
            (feed_title, result)
        });
    }

    let mut total = 0usize;
    while let Some(res) = join_set.join_next().await {
        match res {
            Ok((title, Ok(n))) => total += n,
            Ok((title, Err(e))) => log::warn!("[refresh_all] feed '{title}' failed: {e}"),
            Err(e) => log::warn!("[refresh_all] task panicked: {e}"),
        }
    }

    Ok(total)
}

// ─────────────────────────────────────────────────────────────────────────────
// get_article
// ─────────────────────────────────────────────────────────────────────────────

/// Fetch a single article by its primary key. Returns `None` when not found.
#[server]
pub async fn get_article(id: i64) -> Result<Option<ArticleDto>, ServerFnError> {
    use crate::db::article::get_article_with_feed_title;

    let pool = extract_pool!();

    let row = get_article_with_feed_title(&pool, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(row.map(|r| ArticleDto {
        id: r.id,
        feed_id: r.feed_id,
        title: r.title,
        link: r.link,
        // Rewrite links so they open in a new tab. The Dioxus client-side
        // router intercepts plain <a href="..."> clicks and swallows them;
        // target="_blank" bypasses that interception entirely.
        content: r.content.map(|html| html.replace("<a ", "<a target=\"_blank\" ")),
        author: r.author,
        published_at: r.published_at,
        is_read: r.is_read,
        is_pinned: r.is_pinned,
        feed_title: r.feed_title,
        age: String::new(), // not needed in the reader view
    }))
}

// ─────────────────────────────────────────────────────────────────────────────
// list_articles
// ─────────────────────────────────────────────────────────────────────────────

/// Number of articles returned per page by [`list_articles`].
const PAGE_SIZE: i64 = 50;

/// Return a page of articles for the given selection, ordered newest-first.
///
/// The `selection` parameter is a simple string key:
///   - `"all"`          — every article across all feeds
///   - `"starred"`      — pinned articles only
///   - `"feed:NNN"`     — articles for feed with id NNN
///   - `"category:NNN"` — articles for all feeds in category NNN
///
/// `offset` is the zero-based starting position; pass `0` for the first page.
/// The caller can detect the last page when `result.len() < PAGE_SIZE`.
///
/// Each [`ArticleDto`] includes the feed title (from a JOIN) and a precomputed
/// human-readable `age` string so the client never has to touch timestamps.
#[server]
pub async fn list_articles(selection: String, offset: i64) -> Result<Vec<ArticleDto>, ServerFnError> {
    use crate::db::article::{ArticleSelection, list_articles_for_selection};

    let pool = extract_pool!();

    let sel = if selection == "all" {
        ArticleSelection::All
    } else if selection == "starred" {
        ArticleSelection::Starred
    } else if let Some(id_str) = selection.strip_prefix("feed:") {
        let feed_id: i64 = id_str
            .parse()
            .map_err(|_| ServerFnError::new(format!("Invalid feed id: {id_str}")))?;
        ArticleSelection::Feed(feed_id)
    } else if let Some(id_str) = selection.strip_prefix("category:") {
        let cat_id: i64 = id_str
            .parse()
            .map_err(|_| ServerFnError::new(format!("Invalid category id: {id_str}")))?;
        ArticleSelection::Category(cat_id)
    } else {
        return Err(ServerFnError::new(format!("Unknown selection: {selection}")));
    };

    let rows = list_articles_for_selection(&pool, sel, offset, PAGE_SIZE)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(|r| {
            let age = crate::util::time::format_age(r.published_at.as_deref());
            ArticleDto {
                id: r.id,
                feed_id: r.feed_id,
                title: r.title,
                link: r.link,
                content: r.content,
                author: r.author,
                published_at: r.published_at,
                is_read: r.is_read,
                is_pinned: r.is_pinned,
                feed_title: r.feed_title,
                age,
            }
        })
        .collect())
}

// ─────────────────────────────────────────────────────────────────────────────
// toggle_article_pinned
// ─────────────────────────────────────────────────────────────────────────────

/// Toggle the `is_pinned` flag on an article. Returns the new pinned state.
#[server]
pub async fn toggle_article_pinned(id: i64) -> Result<bool, ServerFnError> {
    use crate::db::article::toggle_pinned;

    let pool = extract_pool!();

    toggle_pinned(&pool, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ─────────────────────────────────────────────────────────────────────────────
// mark_article_read
// ─────────────────────────────────────────────────────────────────────────────

/// Mark an article as read (archived).
#[server]
pub async fn mark_article_read(id: i64) -> Result<(), ServerFnError> {
    use crate::db::article::mark_article_read as db_mark_read;

    let pool = extract_pool!();

    db_mark_read(&pool, id, true)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ─────────────────────────────────────────────────────────────────────────────
// mark_article_unread
// ─────────────────────────────────────────────────────────────────────────────

/// Mark an article as unread (unarchive).
#[server]
pub async fn mark_article_unread(id: i64) -> Result<(), ServerFnError> {
    use crate::db::article::mark_article_read as db_mark_read;

    let pool = extract_pool!();

    db_mark_read(&pool, id, false)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ─────────────────────────────────────────────────────────────────────────────
// search_articles
// ─────────────────────────────────────────────────────────────────────────────

/// Full-text search over all article titles and content.
///
/// Returns up to 25 results ranked by BM25 relevance. Each word in `query`
/// is treated as a prefix match so incremental typing produces results
/// immediately.
#[server]
pub async fn search_articles(query: String) -> Result<Vec<SearchResultDto>, ServerFnError> {
    use crate::db::article::search_articles as db_search;

    let pool = extract_pool!();

    let rows = db_search(&pool, &query, 25)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(|r| {
            let age = crate::util::time::format_age(r.published_at.as_deref());
            SearchResultDto {
                id: r.id,
                title: r.title,
                feed_title: r.feed_title,
                age,
            }
        })
        .collect())
}

// ─────────────────────────────────────────────────────────────────────────────
// export_article_markdown
// ─────────────────────────────────────────────────────────────────────────────

/// Convert an article to Markdown and return it as a string.
///
/// The output includes YAML frontmatter (title, source URL, author, date, feed)
/// followed by the article body converted from HTML to Markdown via `htmd`.
#[server]
pub async fn export_article_markdown(id: i64) -> Result<String, ServerFnError> {
    use crate::db::article::get_article_with_feed_title;

    let pool = extract_pool!();

    let row = get_article_with_feed_title(&pool, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Article not found"))?;

    let mut md = String::new();

    md.push_str("---\n");
    md.push_str(&format!("title: \"{}\"\n", row.title.replace('"', "\\\"")));
    md.push_str(&format!("source: {}\n", row.link));
    if let Some(ref author) = row.author {
        if !author.is_empty() {
            md.push_str(&format!("author: {}\n", author));
        }
    }
    if let Some(ref date) = row.published_at {
        md.push_str(&format!("date: {}\n", &date[..10.min(date.len())]));
    }
    md.push_str(&format!("feed: \"{}\"\n", row.feed_title.replace('"', "\\\"")));
    md.push_str("---\n\n");

    md.push_str(&format!("# {}\n\n", row.title));

    match row.content {
        Some(ref html) => {
            let body = htmd::convert(html).unwrap_or_else(|_| html.clone());
            md.push_str(body.trim());
        }
        None => {
            md.push_str(&format!("[No content available — read on the original site: {}]", row.link));
        }
    }

    Ok(md)
}

// ─────────────────────────────────────────────────────────────────────────────
// get_settings
// ─────────────────────────────────────────────────────────────────────────────

/// Load the persisted user preferences (font, retention, show_read, theme).
#[server]
pub async fn get_settings() -> Result<SettingsDto, ServerFnError> {
    let pool = extract_pool!();

    let s = crate::db::settings::get(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(SettingsDto {
        font: s.font,
        retention: s.retention,
        show_read: s.show_read,
        theme: s.theme,
        title: s.title,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// save_settings
// ─────────────────────────────────────────────────────────────────────────────

/// Persist the current user preferences.
#[server]
pub async fn save_settings(
    font: String,
    retention: String,
    theme: Option<String>,
    title: String,
) -> Result<(), ServerFnError> {
    let pool = extract_pool!();

    crate::db::settings::upsert(&pool, &font, &retention, theme.as_deref(), &title)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}
