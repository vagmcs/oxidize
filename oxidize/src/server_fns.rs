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

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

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

/// Persisted user preferences, transferred across the WASM boundary as plain strings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingsDto {
    pub font: String,
    pub retention: String,
    pub show_read: bool,
    /// `None` = follow OS; `"light"` / `"dark"` = explicit override.
    pub theme: Option<String>,
}

/// The result of a successful `add_feed` call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AddFeedResult {
    pub feed: FeedDto,
    /// Number of articles imported from the initial fetch.
    pub article_count: usize,
}

// ─────────────────────────────────────────────────────────────────────────────
// list_categories
// ─────────────────────────────────────────────────────────────────────────────


/// Return every category, sorted alphabetically, so the UI can populate the
/// category picker in the Add Feed modal and the sidebar.
#[server]
pub async fn list_categories() -> Result<Vec<CategoryDto>, ServerFnError> {
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::api::categories::list_categories as db_list;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::api::categories::rename_category as db_rename;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::api::categories::delete_category as db_delete;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::api::categories::create_category as db_create;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::db::feed::list_feeds_with_unread;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::api::categories::create_category as db_create_cat;
    use crate::api::feeds::add_feed as db_add_feed;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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
    let feed = db_add_feed(&pool, &url, resolved_category_id, title.as_deref())
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    // Query the article count for this feed so the UI can report how many
    // articles were imported on the first fetch.
    let article_count: i64 = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM articles WHERE feed_id = ?")
        .bind(feed.id)
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    Ok(AddFeedResult {
        feed: FeedDto {
            id: feed.id,
            url: feed.url,
            title: feed.title,
            category_id: feed.category_id,
            last_fetched: feed.last_fetched,
            unread_count: article_count,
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
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::api::feeds::update as db_update;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// delete_feed
// ─────────────────────────────────────────────────────────────────────────────

/// Delete a feed and all its articles.
#[server]
pub async fn delete_feed(feed_id: i64) -> Result<(), ServerFnError> {
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::api::feeds::delete as db_delete;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::api::feeds::refresh_feed as api_refresh;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

    api_refresh(&pool, feed_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ─────────────────────────────────────────────────────────────────────────────
// refresh_all_feeds
// ─────────────────────────────────────────────────────────────────────────────

/// Re-fetch every subscribed feed and insert any new articles.
///
/// Returns the total number of newly inserted articles across all feeds.
#[server]
pub async fn refresh_all_feeds() -> Result<usize, ServerFnError> {
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::api::feeds::refresh_feed as api_refresh;
    use crate::db::feed::list_feeds;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

    let feeds = list_feeds(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let mut total = 0usize;
    for feed in feeds {
        match api_refresh(&pool, feed.id).await {
            Ok(n) => total += n,
            Err(e) => log::warn!("[refresh_all] feed '{}' failed: {e}", feed.title),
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
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::db::article::get_article_with_feed_title;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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

/// Return articles for the given selection, ordered newest-first.
///
/// The `selection` parameter is a simple string key:
///   - `"all"`          — every article across all feeds
///   - `"starred"`      — pinned articles only
///   - `"feed:NNN"`     — articles for feed with id NNN
///   - `"category:NNN"` — articles for all feeds in category NNN
///
/// Each [`ArticleDto`] includes the feed title (from a JOIN) and a precomputed
/// human-readable `age` string so the client never has to touch timestamps.
#[server]
pub async fn list_articles(selection: String) -> Result<Vec<ArticleDto>, ServerFnError> {
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::db::article::{ArticleSelection, list_articles_for_selection};

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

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

    let rows = list_articles_for_selection(&pool, sel)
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
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::db::article::toggle_pinned;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

    toggle_pinned(&pool, id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ─────────────────────────────────────────────────────────────────────────────
// mark_article_read
// ─────────────────────────────────────────────────────────────────────────────

/// Mark an article as read.
#[server]
pub async fn mark_article_read(id: i64) -> Result<(), ServerFnError> {
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    use crate::db::article::mark_article_read as db_mark_read;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

    db_mark_read(&pool, id, true)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ─────────────────────────────────────────────────────────────────────────────
// get_settings
// ─────────────────────────────────────────────────────────────────────────────

/// Load the persisted user preferences (font, retention, show_read, theme).
#[server]
pub async fn get_settings() -> Result<SettingsDto, ServerFnError> {
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

    let s = crate::db::settings::get(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(SettingsDto {
        font: s.font,
        retention: s.retention,
        show_read: s.show_read,
        theme: s.theme,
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
    show_read: bool,
    theme: Option<String>,
) -> Result<(), ServerFnError> {
    use axum::Extension;
    use dioxus_fullstack_core::FullstackContext;

    let pool = FullstackContext::extract::<Extension<sqlx::SqlitePool>, _>()
        .await
        .map(|ext| ext.0)
        .map_err(|e| ServerFnError::new(format!("Failed to extract database pool: {e}")))?;

    crate::db::settings::upsert(&pool, &font, &retention, show_read, theme.as_deref())
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}
