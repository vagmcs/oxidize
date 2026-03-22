//! RSS / Atom feed parsing.
//!
//! This module takes the raw bytes returned by [`super::fetch`] and turns them
//! into the normalised [`ParsedFeed`] / [`ParsedArticle`] types defined in
//! [`super`].  It has no knowledge of HTTP — it only deals with bytes.
//!
//! Supported formats (handled transparently by `feed-rs`):
//! - RSS 2.0
//! - RSS 1.0 / RDF
//! - Atom 1.0
//! - JSON Feed 1.x

use feed_rs::model::{Entry, Feed};
use feed_rs::parser;

use super::{FeedError, ParsedArticle, ParsedFeed};

// ── Public API ────────────────────────────────────────────────────────────────

/// Parse raw feed bytes into a [`ParsedFeed`].
///
/// `feed_url` is used in two ways:
/// 1. As a fallback title when the feed document omits a `<title>` element.
/// 2. Stored verbatim in [`ParsedFeed::url`] so the caller does not have to
///    thread it through separately.
///
/// # Errors
///
/// Returns [`FeedError::Parse`] when `feed-rs` cannot recognise the input as
/// any supported feed format.
pub fn parse_feed(bytes: &[u8], feed_url: &str) -> Result<ParsedFeed, FeedError> {
    let feed: Feed = parser::parse(bytes).map_err(|e| FeedError::Parse {
        url: feed_url.to_string(),
        reason: e.to_string(),
    })?;

    let title = extract_feed_title(&feed, feed_url);

    let articles = feed
        .entries
        .iter()
        .filter_map(|entry| parse_entry(entry, feed_url))
        .collect();

    log::debug!(
        "parsed feed '{}' from {feed_url} ({} entries)",
        title,
        feed.entries.len()
    );

    Ok(ParsedFeed {
        title,
        url: feed_url.to_string(),
        articles,
    })
}

// ── Private helpers ───────────────────────────────────────────────────────────

/// Extract the feed-level title, falling back to `feed_url` when absent.
fn extract_feed_title(feed: &Feed, feed_url: &str) -> String {
    feed.title
        .as_ref()
        .map(|t| t.content.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| feed_url.to_string())
}

/// Convert a single `feed-rs` [`Entry`] into a [`ParsedArticle`].
///
/// Returns `None` (and logs a warning) when the entry has no usable link,
/// since a link-less article cannot be meaningfully displayed or deduplicated.
fn parse_entry(entry: &Entry, feed_url: &str) -> Option<ParsedArticle> {
    // ── link ────────────────────────────────────────────────────────────────
    // Prefer the first `alternate` or untyped link; fall back to any link.
    let link = entry
        .links
        .iter()
        .find(|l| {
            // No `rel` attribute means the link is implicitly "alternate".
            l.rel
                .as_deref()
                .map(|r| r == "alternate" || r == "self")
                .unwrap_or(true)
        })
        .or_else(|| entry.links.first())
        .map(|l| l.href.trim().to_string())
        .filter(|s| !s.is_empty());

    let link = match link {
        Some(l) => l,
        None => {
            log::warn!(
                "[parse] skipping entry with no usable link \
                 (feed: {feed_url}, id: {:?})",
                entry.id
            );
            return None;
        }
    };

    // ── guid ────────────────────────────────────────────────────────────────
    // `feed-rs` always populates `entry.id` — it synthesises one when the
    // source feed omits an explicit identifier — so we only fall back to the
    // link when the synthesised id is empty for some reason.
    let guid = if entry.id.trim().is_empty() {
        link.clone()
    } else {
        entry.id.trim().to_string()
    };

    // ── title ───────────────────────────────────────────────────────────────
    let title = entry
        .title
        .as_ref()
        .map(|t| t.content.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "(no title)".to_string());

    // ── content ─────────────────────────────────────────────────────────────
    // Priority: `<content:encoded>` / Atom `<content>` (full body)
    //       then `<description>` / Atom `<summary>` (excerpt / snippet).
    // Content is sanitised before storage so the database always holds clean
    // HTML — inline styles (spacing overrides) and explicit image dimensions
    // are stripped; dangerous elements (scripts, iframes) are removed.
    let content = entry
        .content
        .as_ref()
        .and_then(|c| c.body.as_deref())
        .map(|html| sanitize_html(html))
        .or_else(|| {
            entry
                .summary
                .as_ref()
                .map(|s| sanitize_html(s.content.trim()))
                .filter(|s| !s.is_empty())
        });

    // ── author ──────────────────────────────────────────────────────────────
    // Use the first listed author's name; fall back to their e-mail address.
    let author = entry
        .authors
        .first()
        .map(|p| {
            let name = p.name.trim().to_string();
            if name.is_empty() {
                p.email.as_deref().unwrap_or("").trim().to_string()
            } else {
                name
            }
        })
        .filter(|s| !s.is_empty());

    // ── published_at ────────────────────────────────────────────────────────
    // Prefer the explicit publication date; fall back to the last-updated date.
    let published_at = entry.published.or(entry.updated).map(|dt| dt.to_rfc3339());

    Some(ParsedArticle {
        guid,
        title,
        link,
        content,
        author,
        published_at,
    })
}

/// Sanitise feed HTML before storage.
///
/// `ammonia` defaults already strip:
/// - all `style` attributes (fixes inline spacing/padding overrides)
/// - `<script>`, `<iframe>`, and all event-handler attributes
/// - any tag not on its allow-list
///
/// The only customisation here is restricting `<img>` to `src`, `alt`, and
/// `title` — dropping explicit `width` / `height` attributes so that our CSS
/// (`max-width: 100%; height: auto`) controls image sizing instead.
fn sanitize_html(html: &str) -> String {
    use std::collections::{HashMap, HashSet};

    let img_attrs: HashSet<&str> = ["src", "alt", "title"].into();

    let tag_attrs: HashMap<&str, HashSet<&str>> = [("img", img_attrs)].into();

    // Strip these tags AND their inner content (not just the tag wrapper).
    // `<svg>` and `<button>` are Substack/newsletter UI chrome that bleeds
    // into the feed HTML (e.g., image-expand buttons rendered as boxes).
    let clean_content: HashSet<&str> = ["svg", "button", "script", "style"].into();

    ammonia::Builder::default()
        .tag_attributes(tag_attrs)
        .clean_content_tags(clean_content)
        .link_rel(Some("noopener noreferrer"))
        .clean(html)
        .to_string()
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── Fixture data ─────────────────────────────────────────────────────────

    const RSS2_FEED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/">
  <channel>
    <title>Test Feed</title>
    <link>https://example.com</link>
    <description>A test feed</description>
    <item>
      <title>First Article</title>
      <link>https://example.com/first</link>
      <guid>https://example.com/first</guid>
      <description>Short description of the first article.</description>
      <author>alice@example.com</author>
      <pubDate>Mon, 01 Jan 2024 00:00:00 +0000</pubDate>
    </item>
    <item>
      <title>Second Article</title>
      <link>https://example.com/second</link>
      <guid isPermaLink="false">unique-guid-002</guid>
      <content:encoded><![CDATA[<p>Full body content.</p>]]></content:encoded>
    </item>
    <item>
      <title>Third — no explicit guid</title>
      <link>https://example.com/third</link>
    </item>
  </channel>
</rss>"#;

    const ATOM_FEED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Atom Test Feed</title>
  <id>https://example.com/atom</id>
  <entry>
    <id>tag:example.com,2024:1</id>
    <title>Atom Entry One</title>
    <link href="https://example.com/atom/1"/>
    <author><name>Bob</name></author>
    <updated>2024-06-01T12:00:00Z</updated>
    <published>2024-05-31T08:00:00Z</published>
    <content type="html">&lt;p&gt;Full content here.&lt;/p&gt;</content>
  </entry>
  <entry>
    <id>tag:example.com,2024:2</id>
    <title>Atom Entry Two — summary only</title>
    <link href="https://example.com/atom/2"/>
    <summary>Just a summary.</summary>
    <updated>2024-06-02T09:00:00Z</updated>
  </entry>
</feed>"#;

    const MINIMAL_RSS: &str = r#"<?xml version="1.0"?>
<rss version="2.0">
  <channel>
    <link>https://minimal.example.com</link>
    <description>Minimal</description>
  </channel>
</rss>"#;

    // ── RSS 2.0 tests ─────────────────────────────────────────────────────────

    #[test]
    fn rss2_parses_feed_title() {
        let parsed = parse_feed(RSS2_FEED.as_bytes(), "https://example.com/feed").unwrap();
        assert_eq!(parsed.title, "Test Feed");
    }

    #[test]
    fn rss2_parses_correct_number_of_articles() {
        let parsed = parse_feed(RSS2_FEED.as_bytes(), "https://example.com/feed").unwrap();
        assert_eq!(parsed.articles.len(), 3);
    }

    #[test]
    fn rss2_first_article_core_fields() {
        let parsed = parse_feed(RSS2_FEED.as_bytes(), "https://example.com/feed").unwrap();
        let art = &parsed.articles[0];
        assert_eq!(art.title, "First Article");
        assert_eq!(art.link, "https://example.com/first");
        assert_eq!(art.guid, "https://example.com/first");
    }

    #[test]
    fn rss2_first_article_has_author_and_date() {
        let parsed = parse_feed(RSS2_FEED.as_bytes(), "https://example.com/feed").unwrap();
        let art = &parsed.articles[0];
        // feed-rs normalises the email-style author field
        assert!(art.author.is_some());
        assert!(art.published_at.is_some());
    }

    #[test]
    fn rss2_first_article_has_description_as_content() {
        let parsed = parse_feed(RSS2_FEED.as_bytes(), "https://example.com/feed").unwrap();
        let content = parsed.articles[0].content.as_deref().unwrap_or("");
        assert!(content.contains("Short description"));
    }

    #[test]
    fn rss2_second_article_non_permalink_guid() {
        let parsed = parse_feed(RSS2_FEED.as_bytes(), "https://example.com/feed").unwrap();
        assert_eq!(parsed.articles[1].guid, "unique-guid-002");
    }

    #[test]
    fn rss2_second_article_has_content_encoded() {
        let parsed = parse_feed(RSS2_FEED.as_bytes(), "https://example.com/feed").unwrap();
        let content = parsed.articles[1].content.as_deref().unwrap_or("");
        assert!(content.contains("Full body content"));
    }

    #[test]
    fn rss2_feed_url_stored_in_parsed_feed() {
        let url = "https://example.com/feed";
        let parsed = parse_feed(RSS2_FEED.as_bytes(), url).unwrap();
        assert_eq!(parsed.url, url);
    }

    // ── Atom tests ────────────────────────────────────────────────────────────

    #[test]
    fn atom_parses_feed_title() {
        let parsed = parse_feed(ATOM_FEED.as_bytes(), "https://example.com/atom").unwrap();
        assert_eq!(parsed.title, "Atom Test Feed");
    }

    #[test]
    fn atom_parses_correct_number_of_articles() {
        let parsed = parse_feed(ATOM_FEED.as_bytes(), "https://example.com/atom").unwrap();
        assert_eq!(parsed.articles.len(), 2);
    }

    #[test]
    fn atom_entry_author_name() {
        let parsed = parse_feed(ATOM_FEED.as_bytes(), "https://example.com/atom").unwrap();
        assert_eq!(parsed.articles[0].author.as_deref(), Some("Bob"));
    }

    #[test]
    fn atom_entry_prefers_published_over_updated() {
        let parsed = parse_feed(ATOM_FEED.as_bytes(), "https://example.com/atom").unwrap();
        // published = 2024-05-31; updated = 2024-06-01
        let date = parsed.articles[0].published_at.as_deref().unwrap();
        assert!(date.starts_with("2024-05-31"));
    }

    #[test]
    fn atom_entry_falls_back_to_updated_when_no_published() {
        let parsed = parse_feed(ATOM_FEED.as_bytes(), "https://example.com/atom").unwrap();
        let date = parsed.articles[1].published_at.as_deref().unwrap();
        assert!(date.starts_with("2024-06-02"));
    }

    #[test]
    fn atom_entry_full_content() {
        let parsed = parse_feed(ATOM_FEED.as_bytes(), "https://example.com/atom").unwrap();
        assert!(
            parsed.articles[0]
                .content
                .as_deref()
                .unwrap()
                .contains("Full content here")
        );
    }

    #[test]
    fn atom_entry_falls_back_to_summary() {
        let parsed = parse_feed(ATOM_FEED.as_bytes(), "https://example.com/atom").unwrap();
        assert_eq!(
            parsed.articles[1].content.as_deref(),
            Some("Just a summary.")
        );
    }

    // ── Edge cases ────────────────────────────────────────────────────────────

    #[test]
    fn fallback_title_when_feed_omits_title() {
        let parsed =
            parse_feed(MINIMAL_RSS.as_bytes(), "https://minimal.example.com/feed").unwrap();
        assert_eq!(parsed.title, "https://minimal.example.com/feed");
    }

    #[test]
    fn invalid_bytes_return_parse_error() {
        let result = parse_feed(b"this is not a feed at all!!!", "https://example.com");
        assert!(
            matches!(result, Err(FeedError::Parse { .. })),
            "expected FeedError::Parse, got {result:?}"
        );
    }

    #[test]
    fn parse_error_includes_url() {
        let result = parse_feed(b"garbage", "https://bad.example.com/feed");
        if let Err(FeedError::Parse { url, .. }) = result {
            assert_eq!(url, "https://bad.example.com/feed");
        } else {
            panic!("expected FeedError::Parse");
        }
    }
}
