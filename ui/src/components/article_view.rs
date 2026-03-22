#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::settings_modal::ReaderFont;
use crate::mock::{Article, mock_articles};

// ─────────────────────────────────────────────────────────────
// ReaderPane
// ─────────────────────────────────────────────────────────────

#[component]
pub fn ReaderPane(selected_article_id: Option<u32>, reader_font: ReaderFont) -> Element {
    let articles = mock_articles();
    let article = selected_article_id.and_then(|id| articles.into_iter().find(|a| a.id == id));

    rsx! {
        div {
            style: "flex:1; height:100vh; overflow-y:auto; background:var(--bg);",

            if let Some(a) = article {
                ReaderContent { article: a, reader_font }
            } else {
                ReaderEmpty {}
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// ReaderEmpty
// ─────────────────────────────────────────────────────────────

#[component]
fn ReaderEmpty() -> Element {
    rsx! {
        div {
            style: "display:flex; flex-direction:column; align-items:center; justify-content:center; height:100%; gap:16px;",
            span {
                style: "font-size:72px; font-weight:800; color:var(--border); letter-spacing:-4px; line-height:1; user-select:none;",
                "O"
            }
            span {
                style: "font-size:14px; color:var(--text-muted);",
                "Select an article to read"
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// ReaderContent
// ─────────────────────────────────────────────────────────────

#[component]
fn ReaderContent(article: Article, reader_font: ReaderFont) -> Element {
    let pin_icon_class = if article.is_starred {
        "ph ph-push-pin-fill"
    } else {
        "ph ph-push-pin"
    };
    let star_color = if article.is_starred {
        "var(--accent)"
    } else {
        "var(--text-muted)"
    };
    let star_title = if article.is_starred {
        "Unpin article"
    } else {
        "Pin article"
    };
    let body = article.body;

    rsx! {
        div {
            style: "padding:48px 32px; max-width:calc(72ch + 64px); margin:0 auto;",

            // Feed · author · date
            div {
                style: "font-size:11px; font-weight:600; letter-spacing:0.07em; text-transform:uppercase; color:var(--text-muted); margin-bottom:12px;",
                "{article.feed_name}  ·  {article.author}  ·  {article.published}"
            }

            // Title + star
            div {
                style: "display:flex; align-items:flex-start; gap:12px; margin-bottom:20px;",
                h1 {
                    style: "font-size:28px; font-weight:600; line-height:1.3; color:var(--text-primary); flex:1; font-family:{reader_font.css_value()};",
                    "{article.title}"
                }
                span {
                    style: "font-size:22px; color:{star_color}; cursor:pointer; flex-shrink:0; margin-top:4px; user-select:none;",
                    title: "{star_title}",
                    i { class: "{pin_icon_class}", style: "font-size:22px;" }
                }
            }

            // Divider
            hr { style: "border:none; border-top:1px solid var(--border); margin-bottom:28px;" }

            // Prose body
            div {
                class: "prose",
                dangerous_inner_html: "{body}",
            }

            // Footer
            div {
                style: "margin-top:40px; padding-top:24px; border-top:1px solid var(--border);",
                a {
                    href: "#",
                    style: "font-size:13px; font-weight:500; color:var(--accent); text-decoration:none;",
                    "Open original →"
                }
            }
        }
    }
}
