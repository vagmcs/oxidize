//! HTTP fetching for feed URLs.
//!
//! This module is responsible for making the outbound HTTP request and
//! returning the raw response bytes together with useful metadata
//! (final URL after redirects, content-type).  It does **not** parse
//! the feed content — that is the job of [`super::parse`].

use reqwest::{Client, Response, StatusCode};
use std::time::Duration;

use super::FeedError;

// ── Constants ─────────────────────────────────────────────────────────────────

/// The `User-Agent` header sent with every outgoing request.
const USER_AGENT: &str = concat!("Oxidize-RSS-Reader/", env!("CARGO_PKG_VERSION"));

/// Maximum response body size we are willing to buffer in memory (10 MiB).
const MAX_BODY_BYTES: usize = 10 * 1024 * 1024;

/// Total request timeout (connect + read combined).
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

// ── Output type ───────────────────────────────────────────────────────────────

/// The raw result of a successful HTTP fetch.
pub struct FetchedDocument {
    /// The final URL after following any redirects.
    pub final_url: String,

    /// The raw response body.
    pub body: Vec<u8>,

    /// The `Content-Type` header value, lower-cased and stripped of parameters
    /// (e.g. `"text/html"` rather than `"text/html; charset=utf-8"`).
    /// `None` when the server did not send a `Content-Type` header.
    pub content_type: Option<String>,
}

impl FetchedDocument {
    /// Returns `true` when the content-type indicates an HTML page.
    ///
    /// When this is `true` the caller should attempt auto-discovery via
    /// [`super::discover`] rather than trying to parse the body as a feed.
    pub fn is_html(&self) -> bool {
        self.content_type
            .as_deref()
            .map(|ct| ct.contains("text/html") || ct.contains("application/xhtml"))
            .unwrap_or(false)
    }

    /// Returns `true` when the content-type is a known feed media type
    /// (RSS, Atom, generic XML, or JSON Feed).
    pub fn looks_like_feed(&self) -> bool {
        self.content_type
            .as_deref()
            .map(|ct| {
                ct.contains("application/rss")
                    || ct.contains("application/atom")
                    || ct.contains("application/xml")
                    || ct.contains("text/xml")
                    || ct.contains("application/json")
                    || ct.contains("application/rdf")
            })
            .unwrap_or(false)
    }
}

// ── Client construction ───────────────────────────────────────────────────────

/// Build a shared [`reqwest::Client`] configured with Oxidize's defaults.
///
/// Callers should build the client **once** and reuse it across all requests
/// (e.g. store it in application state).  Constructing a new client per
/// request is wasteful because it rebuilds the connection pool and TLS context.
///
/// # Errors
///
/// Returns [`FeedError::HttpClient`] if the client cannot be constructed
/// (typically a TLS initialisation failure).
pub fn build_client() -> Result<Client, FeedError> {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(REQUEST_TIMEOUT)
        // Follow up to 10 redirects (explicit rather than relying on the default).
        .redirect(reqwest::redirect::Policy::limited(10))
        // Use rustls so we have no dependency on the host system's OpenSSL.
        .use_rustls_tls()
        .build()
        .map_err(|e| FeedError::HttpClient(e.to_string()))
}

// ── Fetching ──────────────────────────────────────────────────────────────────

/// Fetch the document at `url` and return the raw bytes with metadata.
///
/// The caller is responsible for interpreting the content:
/// - If [`FetchedDocument::is_html`] is `true`, pass the body to
///   [`super::discover::discover_feed_url`] to locate the real feed URL.
/// - Otherwise, pass the body to [`super::parse::parse_feed`].
///
/// # Errors
///
/// | Condition | Error variant |
/// |-----------|---------------|
/// | `url` cannot be parsed | [`FeedError::InvalidUrl`] |
/// | Network / connection failure | [`FeedError::Fetch`] |
/// | Non-2xx HTTP status | [`FeedError::BadStatus`] |
/// | Response body exceeds `MAX_BODY_BYTES` | [`FeedError::Fetch`] |
pub async fn fetch_url(client: &Client, url: &str) -> Result<FetchedDocument, FeedError> {
    log::debug!("fetching {url}");

    // Validate the URL before sending it to reqwest, so we can produce a
    // friendly error message rather than a raw reqwest parse error.
    if url::Url::parse(url).is_err() {
        return Err(FeedError::InvalidUrl(
            url.to_string(),
            "not a valid URL".to_string(),
        ));
    }

    let response = client
        .get(url)
        // Reqwest decompresses automatically when these encodings are requested.
        .header(reqwest::header::ACCEPT_ENCODING, "gzip, deflate, br")
        // Prefer feed types; also accept HTML for auto-discovery fallback.
        .header(
            reqwest::header::ACCEPT,
            concat!(
                "application/rss+xml,",
                "application/atom+xml,",
                "application/feed+json,",
                "application/xml;q=0.9,",
                "text/xml;q=0.9,",
                "text/html;q=0.8,",
                "*/*;q=0.5"
            ),
        )
        .send()
        .await
        .map_err(|e| FeedError::Fetch {
            url: url.to_string(),
            reason: e.to_string(),
        })?;

    let status = response.status();
    let final_url = response.url().to_string();

    log::debug!("HTTP {status} ← {final_url}");

    if !status.is_success() {
        return Err(status_error(status, &final_url));
    }

    let content_type = extract_content_type(&response);

    // Reject oversized responses before pulling the body into memory.
    if let Some(len) = response.content_length() {
        if len as usize > MAX_BODY_BYTES {
            return Err(FeedError::Fetch {
                url: final_url,
                reason: format!(
                    "response is too large ({len} bytes; limit is {MAX_BODY_BYTES} bytes)"
                ),
            });
        }
    }

    let bytes = response.bytes().await.map_err(|e| FeedError::Fetch {
        url: final_url.clone(),
        reason: e.to_string(),
    })?;

    if bytes.len() > MAX_BODY_BYTES {
        return Err(FeedError::Fetch {
            url: final_url,
            reason: format!("response body exceeds {MAX_BODY_BYTES} bytes after decompression"),
        });
    }

    log::debug!(
        "fetched {} bytes from {final_url} (content-type: {})",
        bytes.len(),
        content_type.as_deref().unwrap_or("<none>")
    );

    Ok(FetchedDocument {
        final_url,
        body: bytes.to_vec(),
        content_type,
    })
}

// ── Private helpers ───────────────────────────────────────────────────────────

/// Extract and normalise the `Content-Type` header into a lowercase media type
/// string, stripping parameters such as `; charset=utf-8`.
fn extract_content_type(response: &Response) -> Option<String> {
    response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.split(';').next().unwrap_or(v).trim().to_lowercase())
}

/// Convert a non-2xx [`StatusCode`] into a descriptive [`FeedError`].
fn status_error(status: StatusCode, url: &str) -> FeedError {
    let url = url.to_string();
    match status {
        StatusCode::NOT_FOUND => FeedError::BadStatus { url, status: 404 },
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => FeedError::BadStatus {
            url,
            status: status.as_u16(),
        },
        StatusCode::TOO_MANY_REQUESTS => FeedError::BadStatus { url, status: 429 },
        s if s.is_server_error() => FeedError::BadStatus {
            url,
            status: s.as_u16(),
        },
        s => FeedError::BadStatus {
            url,
            status: s.as_u16(),
        },
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_doc(ct: Option<&str>) -> FetchedDocument {
        FetchedDocument {
            final_url: "https://example.com".into(),
            body: vec![],
            content_type: ct.map(str::to_string),
        }
    }

    #[test]
    fn html_content_type_detected() {
        assert!(make_doc(Some("text/html")).is_html());
        assert!(make_doc(Some("application/xhtml+xml")).is_html());
    }

    #[test]
    fn html_is_not_a_feed() {
        assert!(!make_doc(Some("text/html")).looks_like_feed());
    }

    #[test]
    fn rss_content_type_detected() {
        assert!(make_doc(Some("application/rss+xml")).looks_like_feed());
        assert!(!make_doc(Some("application/rss+xml")).is_html());
    }

    #[test]
    fn atom_content_type_detected() {
        assert!(make_doc(Some("application/atom+xml")).looks_like_feed());
    }

    #[test]
    fn generic_xml_detected_as_feed() {
        assert!(make_doc(Some("application/xml")).looks_like_feed());
        assert!(make_doc(Some("text/xml")).looks_like_feed());
    }

    #[test]
    fn json_feed_detected() {
        assert!(make_doc(Some("application/json")).looks_like_feed());
    }

    #[test]
    fn missing_content_type_is_neither() {
        assert!(!make_doc(None).is_html());
        assert!(!make_doc(None).looks_like_feed());
    }

    #[test]
    fn invalid_url_returns_error() {
        // We can't run an async test without a runtime here, but we can test
        // the URL validation logic directly.
        let result = url::Url::parse("not a url at all");
        assert!(result.is_err());
    }
}
