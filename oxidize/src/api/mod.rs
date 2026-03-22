//! API layer — server-side handler functions that the Dioxus UI will call.
//!
//! Each sub-module corresponds to a domain area:
//!
//! - [`categories`] — create / rename / delete categories
//! - [`feeds`]      — add / delete / move feeds; preview before subscribing
//!
//! # Error handling
//!
//! All public functions return [`ApiError`], which is a thin wrapper that
//! maps [`db::DbError`] and [`crate::feed::FeedError`] into user-facing
//! messages suitable for display in the UI.

pub mod categories;
pub mod feeds;

use thiserror::Error;

use crate::feed::FeedError;
use crate::db::DbError;

// ── Error type ────────────────────────────────────────────────────────────────

/// All errors that can be returned by the API layer.
///
/// Variants are kept coarse-grained so the UI can branch on them without
/// pattern-matching deeply into internal error types.
#[derive(Debug, Error)]
pub enum ApiError {
    // ── Input validation ─────────────────────────────────────────────────────
    /// The caller supplied invalid input (empty name, malformed URL, etc.).
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    // ── Not found ────────────────────────────────────────────────────────────
    /// The requested resource does not exist.
    #[error("Not found: {0}")]
    NotFound(String),

    // ── Conflict ─────────────────────────────────────────────────────────────
    /// The operation would violate a uniqueness constraint.
    #[error("Conflict: {0}")]
    Conflict(String),

    /// Input failed validation (empty name, malformed URL, etc.) — alias kept
    /// for internal use so sub-modules can construct this variant directly.
    #[error("Validation error: {0}")]
    Validation(String),

    // ── Feed pipeline ────────────────────────────────────────────────────────
    /// A network-level error occurred while fetching the feed.
    #[error("Could not reach the feed: {0}")]
    FeedFetch(String),

    /// The URL returned HTML but no feed link could be auto-discovered.
    #[error("No RSS/Atom feed found at that URL: {0}")]
    FeedNotDiscovered(String),

    /// The fetched content could not be parsed as a valid feed.
    #[error("Failed to parse feed: {0}")]
    FeedParse(String),

    // ── Database ─────────────────────────────────────────────────────────────
    /// An unexpected database error.
    #[error("Database error: {0}")]
    Database(String),

    /// Alias used internally so sub-modules can write `ApiError::Db(...)`.
    #[error("Database error: {0}")]
    Db(String),
}

// ── Conversions ───────────────────────────────────────────────────────────────

impl From<DbError> for ApiError {
    fn from(e: DbError) -> Self {
        match e {
            DbError::NotFound(msg) => ApiError::NotFound(msg),
            DbError::Conflict(msg) | DbError::Duplicate(msg) => ApiError::Conflict(msg),
            DbError::Validation(msg) => ApiError::Validation(msg),
            DbError::Sqlx(inner) => ApiError::Database(inner.to_string()),
            DbError::Migrate(inner) => ApiError::Database(inner.to_string()),
        }
    }
}

impl From<FeedError> for ApiError {
    fn from(e: FeedError) -> Self {
        match e {
            FeedError::InvalidUrl(url, reason) => {
                ApiError::InvalidInput(format!("'{url}' is not a valid URL: {reason}"))
            }
            FeedError::Fetch { url, reason } => {
                ApiError::FeedFetch(format!("{reason} (url: {url})"))
            }
            FeedError::BadStatus { url, status } => {
                ApiError::FeedFetch(format!("HTTP {status} from {url}"))
            }
            FeedError::HttpClient(msg) => ApiError::FeedFetch(msg),
            FeedError::Parse { url, reason } => {
                ApiError::FeedParse(format!("{reason} (url: {url})"))
            }
            FeedError::NotAFeed { url } => ApiError::FeedNotDiscovered(url),
        }
    }
}
