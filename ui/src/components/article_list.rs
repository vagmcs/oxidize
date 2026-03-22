#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::mock::{Article, mock_articles, mock_categories, mock_feeds};
use crate::pages::home::Selection;

// ─────────────────────────────────────────────────────────────
// ArticleList
// ─────────────────────────────────────────────────────────────

#[component]
pub fn ArticleList(
    width: f64,
    selection: Selection,
    selected_article_id: Option<u32>,
    on_select_article: EventHandler<u32>,
) -> Element {
    let articles = mock_articles();
    let feeds = mock_feeds();
    let categories = mock_categories();

    // Filter articles according to the current selection
    let visible: Vec<Article> = articles
        .into_iter()
        .filter(|a| match &selection {
            Selection::All => true,
            Selection::Starred => a.is_starred,
            Selection::Category(cat_id) => feeds
                .iter()
                .find(|f| f.id == a.feed_id)
                .map(|f| f.category_id == *cat_id)
                .unwrap_or(false),
            Selection::Feed(feed_id) => a.feed_id == *feed_id,
        })
        .collect();

    // Derive a human-readable header title
    let header_title: &str = match &selection {
        Selection::All => "All Feeds",
        Selection::Starred => "Pinned",
        Selection::Category(cat_id) => categories
            .iter()
            .find(|c| c.id == *cat_id)
            .map(|c| c.name)
            .unwrap_or("Category"),
        Selection::Feed(feed_id) => feeds
            .iter()
            .find(|f| f.id == *feed_id)
            .map(|f| f.title)
            .unwrap_or("Feed"),
    };

    rsx! {
        div {
            style: "width:{width}px; min-width:{width}px; height:100vh; overflow-y:auto; background:var(--bg); display:flex; flex-direction:column;",

            // Sticky header
            div {
                style: "padding:16px 16px 12px; position:sticky; top:0; background:var(--bg); z-index:1; border-bottom:1px solid var(--border);",
                span {
                    style: "font-size:11px; font-weight:600; letter-spacing:0.08em; text-transform:uppercase; color:var(--text-muted);",
                    "{header_title}"
                }
            }

            div { style: "flex:1;",
                if visible.is_empty() {
                    div {
                        style: "padding:48px 16px; text-align:center; color:var(--text-muted); font-size:13px;",
                        "No articles"
                    }
                }

                for (i, article) in visible.iter().enumerate() {
                    ArticleCard {
                        key: "{article.id}",
                        article: article.clone(),
                        is_active: selected_article_id == Some(article.id),
                        show_divider: i < visible.len() - 1,
                        on_select: move |id: u32| on_select_article.call(id),
                    }
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// ArticleCard
// ─────────────────────────────────────────────────────────────

#[component]
fn ArticleCard(
    article: Article,
    is_active: bool,
    show_divider: bool,
    on_select: EventHandler<u32>,
) -> Element {
    let article_id = article.id;
    let card_bg = if is_active {
        "rgba(217,119,6,0.08)"
    } else {
        "transparent"
    };
    let dot_bg = if !article.is_read {
        "var(--accent)"
    } else {
        "transparent"
    };
    let title_weight = if !article.is_read { "600" } else { "400" };

    rsx! {
        div {
            style: "position:relative; cursor:pointer;",
            onclick: move |_| on_select.call(article_id),

            div {
                class: "article-card-inner",
                style: "display:flex; align-items:flex-start; padding:12px 16px; background:{card_bg}; gap:10px;",

                // Unread dot
                div {
                    style: "margin-top:6px; width:6px; min-width:6px; height:6px; border-radius:50%; background:{dot_bg}; flex-shrink:0;",
                }

                div { style: "flex:1; min-width:0;",
                    div {
                        class: "article-title",
                        style: "font-size:13px; font-weight:{title_weight}; color:var(--text-primary); line-height:1.4; margin-bottom:4px;",
                        title: "{article.title}",
                        "{article.title}"
                    }
                    div {
                        style: "display:flex; align-items:center; justify-content:space-between; gap:8px;",
                        span {
                            style: "font-size:11px; color:var(--text-muted); white-space:nowrap; overflow:hidden; text-overflow:ellipsis;",
                            "{article.feed_name} · {article.age}"
                        }
                        if article.is_starred {
                            i { class: "ph ph-push-pin-fill", style: "font-size:13px; color:var(--accent); flex-shrink:0;" }
                        }
                    }
                }
            }

            if show_divider {
                div { style: "height:1px; background:var(--border); margin:0 16px;" }
            }
        }
    }
}
