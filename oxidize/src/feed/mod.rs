//! Feed module — HTTP fetching, RSS/Atom parsing, and HTML auto-discovery.
//!
//! The public pipeline is:
//!
//! ```text
//! discover::discover_feed_url  (HTML page → feed URL, or pass-through)
//!       ↓
//! fetch::fetch_url             (feed URL → raw bytes + metadata)
//!       ↓
//! parse::parse_feed            (raw bytes → ParsedFeed)
//! ```
//!
//! All errors from every stage are unified into [`FeedError`].

pub mod discover;
pub mod fetch;
pub mod parse;

use thiserror::Error;

// ── Unified error type ────────────────────────────────────────────────────────

/// All errors that can arise anywhere in the feed pipeline.
#[derive(Debug, Error)]
pub enum FeedError {
    // ── fetch stage ──────────────────────────────────────────────────────────
    /// The URL string could not be parsed as a valid HTTP/HTTPS URL.
    #[error("Invalid URL '{0}': {1}")]
    InvalidUrl(String, String),

    /// A network-level failure occurred (DNS, connection refused, timeout, …).
    #[error("Network error while fetching '{url}': {reason}")]
    Fetch { url: String, reason: String },

    /// The server returned a non-2xx HTTP status code.
    #[error("Server returned HTTP {status} for '{url}'")]
    BadStatus { url: String, status: u16 },

    /// The HTTP client itself could not be constructed (TLS initialisation, etc.).
    #[error("Failed to build HTTP client: {0}")]
    HttpClient(String),

    // ── parse stage ──────────────────────────────────────────────────────────
    /// The fetched bytes could not be parsed as any known feed format.
    #[error("Failed to parse feed from '{url}': {reason}")]
    Parse { url: String, reason: String },

    // ── discover stage ───────────────────────────────────────────────────────
    /// The page was HTML but contained no recognisable `<link rel="alternate">` feed tag.
    #[error("No RSS/Atom feed link found in the HTML at '{url}'")]
    NotAFeed { url: String },
}

// ── Shared output types ───────────────────────────────────────────────────────

/// A single normalised article / entry from any feed format (RSS 2.0, RSS 1.0, Atom).
#[derive(Debug, Clone)]
pub struct ParsedArticle {
    /// Deduplication key — the entry's `<guid>` (RSS) or `<id>` (Atom),
    /// falling back to the article link when both are absent.
    pub guid: String,
    /// Article headline.
    pub title: String,
    /// Canonical URL of the article.
    pub link: String,
    /// Full article body HTML, if available.  Prefers `<content:encoded>` /
    /// Atom `<content>` over `<description>` / `<summary>`.
    pub content: Option<String>,
    /// Primary author name or e-mail address.
    pub author: Option<String>,
    /// Publication timestamp as an RFC 3339 string, if the feed provided one.
    pub published_at: Option<String>,
}

/// The result of successfully parsing a feed document.
#[derive(Debug, Clone)]
pub struct ParsedFeed {
    /// The feed's human-readable title (e.g. "Hacker News").
    /// Falls back to the feed URL when the document omits a title.
    pub title: String,
    /// The canonical URL of the feed (the final URL after any HTTP redirects).
    pub url: String,
    /// All articles/entries found in the feed document, in document order.
    pub articles: Vec<ParsedArticle>,
}
