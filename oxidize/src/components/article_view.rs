#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::settings_modal::ReaderFont;
use crate::server_fns::{ArticleDto, get_article};

// ─────────────────────────────────────────────────────────────
// ReaderPane
// ─────────────────────────────────────────────────────────────

#[component]
pub fn ReaderPane(selected_article_id: Signal<Option<i64>>, reader_font: ReaderFont) -> Element {
    let article_future = use_resource(move || async move {
        match selected_article_id() {  // reading the signal — tracked reactively
            Some(id) => get_article(id).await,
            None => Ok(None),
        }
    });

    rsx! {
        div {
            style: "flex:1; height:100vh; overflow-y:auto; background:var(--bg);",

            match &*article_future.read() {
                // No article selected yet
                None | Some(Ok(None)) => rsx! { ReaderEmpty {} },
                Some(Ok(Some(article))) => rsx! {
                    ReaderContent { article: article.clone(), reader_font }
                },
                Some(Err(e)) => rsx! {
                    div {
                        style: "display:flex; align-items:center; justify-content:center; height:100%; font-size:13px; color:#ef4444;",
                        "Error loading article: {e}"
                    }
                },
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
fn ReaderContent(article: ArticleDto, reader_font: ReaderFont) -> Element {
    let pin_icon_class = if article.is_pinned {
        "ph ph-push-pin-fill"
    } else {
        "ph ph-push-pin"
    };
    let star_color = if article.is_pinned {
        "var(--accent)"
    } else {
        "var(--text-muted)"
    };
    let star_title = if article.is_pinned {
        "Unpin article"
    } else {
        "Pin article"
    };

    let meta = {
        let mut parts = vec![article.feed_title.clone()];
        if let Some(ref author) = article.author {
            if !author.is_empty() {
                parts.push(author.clone());
            }
        }
        if let Some(ref date) = article.published_at {
            parts.push(date[..10].to_string()); // YYYY-MM-DD
        }
        parts.join("  ·  ")
    };

    let body = article.content.unwrap_or_default();
    let link = article.link.clone();

    rsx! {
        div {
            style: "padding:48px 32px; max-width:calc(72ch + 64px); margin:0 auto;",

            // Feed · author · date
            div {
                style: "font-size:11px; font-weight:600; letter-spacing:0.07em; text-transform:uppercase; color:var(--text-muted); margin-bottom:12px;",
                "{meta}"
            }

            // Title + actions
            div {
                style: "display:flex; align-items:flex-start; gap:12px; margin-bottom:20px;",
                h1 {
                    style: "font-size:28px; font-weight:600; line-height:1.3; color:var(--text-primary); flex:1; font-family:{reader_font.css_value()};",
                    "{article.title}"
                }
                a {
                    href: "{link}",
                    target: "_blank",
                    style: "font-size:22px; color:var(--text-muted); flex-shrink:0; margin-top:4px; user-select:none; text-decoration:none; line-height:1;",
                    title: "Open original article",
                    i { class: "ph ph-arrow-square-out", style: "font-size:22px;" }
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
            if body.is_empty() {
                div {
                    style: "color:var(--text-muted); font-size:14px;",
                    "No content available. "
                    a {
                        href: "{link}",
                        target: "_blank",
                        style: "color:var(--accent); text-decoration:none;",
                        "Read on the original site →"
                    }
                }
            } else {
                div {
                    class: "prose",
                    dangerous_inner_html: "{body}",
                }
            }
        }
    }
}
