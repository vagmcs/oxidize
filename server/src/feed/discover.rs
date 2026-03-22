//! Auto-discovery of RSS/Atom feed URLs embedded in HTML pages.
//!
//! When a user supplies a URL that returns an HTML page rather than a raw
//! feed, this module scans the document's `<head>` for `<link>` elements
//! that follow the standard feed auto-discovery convention:
//!
//! ```html
//! <link rel="alternate" type="application/rss+xml"  href="…" />
//! <link rel="alternate" type="application/atom+xml" href="…" />
//! ```
//!
//! Reference: <https://www.rssboard.org/rss-autodiscovery>

use scraper::{Html, Selector};
use url::Url;

use crate::feed::FeedError;

/// MIME types that identify RSS or Atom feeds.
const FEED_MIME_TYPES: &[&str] = &[
    "application/rss+xml",
    "application/atom+xml",
    "application/feed+json", // JSON Feed — nice to support too
    "application/rdf+xml",   // RSS 1.0 (RDF)
];

/// Scans an HTML document for `<link rel="alternate">` feed URLs.
///
/// Returns a list of absolute feed URLs found in the document, in document
/// order.  The list is empty when no feed links are present.
///
/// `base_url` is the URL that the HTML was fetched from; it is used to
/// resolve relative `href` values.
pub fn discover_feed_urls(html: &str, base_url: &Url) -> Vec<Url> {
    let document = Html::parse_document(html);

    // `<link>` elements only appear in `<head>`, but parsing the whole
    // document is fine — scraper handles it gracefully.
    let selector =
        Selector::parse("link[rel~='alternate']").expect("hard-coded selector is always valid");

    let mut urls = Vec::new();

    for element in document.select(&selector) {
        let Some(mime) = element.value().attr("type") else {
            continue;
        };

        if !is_feed_mime(mime) {
            continue;
        }

        let Some(href) = element.value().attr("href") else {
            continue;
        };

        match resolve_url(href, base_url) {
            Ok(url) => {
                log::debug!("auto-discovered feed URL: {url}");
                urls.push(url);
            }
            Err(e) => {
                log::warn!("skipping malformed href {href:?} in auto-discovery: {e}");
            }
        }
    }

    urls
}

/// Attempts to auto-discover a single feed URL from an HTML page.
///
/// Returns the **first** feed link found, or a [`FeedError::NotAFeed`] error
/// when the page contains no recognised feed links at all.
pub fn discover_feed_url(html: &str, base_url: &Url) -> Result<Url, FeedError> {
    discover_feed_urls(html, base_url)
        .into_iter()
        .next()
        .ok_or_else(|| FeedError::NotAFeed {
            url: base_url.to_string(),
        })
}

// ── helpers ──────────────────────────────────────────────────────────────────

/// Returns `true` when `mime` (possibly with parameters like `; charset=utf-8`)
/// matches one of the known feed MIME types.
fn is_feed_mime(mime: &str) -> bool {
    // Strip optional parameters (e.g. `application/rss+xml; charset=utf-8`).
    let base = mime.split(';').next().unwrap_or(mime).trim();
    FEED_MIME_TYPES
        .iter()
        .any(|&known| known.eq_ignore_ascii_case(base))
}

/// Resolves `href` against `base`, handling both absolute and relative URLs.
fn resolve_url(href: &str, base: &Url) -> Result<Url, url::ParseError> {
    // `Url::parse` returns an absolute URL when `href` is absolute, or an
    // error when it is relative.  We use `base.join` which handles both.
    base.join(href)
}

// ── tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Url {
        Url::parse("https://example.com/blog/").unwrap()
    }

    #[test]
    fn finds_rss_link() {
        let html = r#"<!DOCTYPE html>
<html><head>
  <link rel="alternate" type="application/rss+xml" href="/feed.xml" title="RSS" />
</head><body></body></html>"#;

        let urls = discover_feed_urls(html, &base());
        assert_eq!(urls.len(), 1);
        assert_eq!(urls[0].as_str(), "https://example.com/feed.xml");
    }

    #[test]
    fn finds_atom_link() {
        let html = r#"<!DOCTYPE html>
<html><head>
  <link rel="alternate" type="application/atom+xml" href="https://feeds.example.com/atom.xml" />
</head><body></body></html>"#;

        let urls = discover_feed_urls(html, &base());
        assert_eq!(urls.len(), 1);
        assert_eq!(urls[0].as_str(), "https://feeds.example.com/atom.xml");
    }

    #[test]
    fn finds_multiple_feed_links() {
        let html = r#"<!DOCTYPE html>
<html><head>
  <link rel="alternate" type="application/rss+xml"  href="/rss.xml"  title="RSS"  />
  <link rel="alternate" type="application/atom+xml" href="/atom.xml" title="Atom" />
</head><body></body></html>"#;

        let urls = discover_feed_urls(html, &base());
        assert_eq!(urls.len(), 2);
    }

    #[test]
    fn ignores_non_feed_link_elements() {
        let html = r#"<!DOCTYPE html>
<html><head>
  <link rel="stylesheet" type="text/css" href="/style.css" />
  <link rel="alternate" type="application/rss+xml" href="/feed.xml" />
</head><body></body></html>"#;

        let urls = discover_feed_urls(html, &base());
        assert_eq!(urls.len(), 1);
    }

    #[test]
    fn returns_empty_when_no_feed_links() {
        let html = r#"<!DOCTYPE html>
<html><head><title>No feeds here</title></head><body></body></html>"#;

        let urls = discover_feed_urls(html, &base());
        assert!(urls.is_empty());
    }

    #[test]
    fn discover_feed_url_errors_when_none_found() {
        let html = "<html><head></head><body></body></html>";
        let result = discover_feed_url(html, &base());
        assert!(matches!(result, Err(FeedError::NotAFeed { .. })));
    }

    #[test]
    fn discover_feed_url_returns_first_match() {
        let html = r#"<!DOCTYPE html>
<html><head>
  <link rel="alternate" type="application/rss+xml"  href="/rss.xml"  />
  <link rel="alternate" type="application/atom+xml" href="/atom.xml" />
</head><body></body></html>"#;

        let url = discover_feed_url(html, &base()).unwrap();
        assert_eq!(url.as_str(), "https://example.com/rss.xml");
    }

    #[test]
    fn handles_mime_with_charset_parameter() {
        let html = r#"<!DOCTYPE html>
<html><head>
  <link rel="alternate" type="application/rss+xml; charset=utf-8" href="/feed.xml" />
</head><body></body></html>"#;

        let urls = discover_feed_urls(html, &base());
        assert_eq!(urls.len(), 1);
    }

    #[test]
    fn resolve_relative_href() {
        let base = Url::parse("https://example.com/news/").unwrap();
        let url = resolve_url("../feed.xml", &base).unwrap();
        assert_eq!(url.as_str(), "https://example.com/feed.xml");
    }
}
