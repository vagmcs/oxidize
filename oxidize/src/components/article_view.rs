#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::settings_modal::ReaderFont;
use crate::pages::home::FeedsRefresh;
use crate::server_fns::{ArticleDto, get_article, toggle_article_pinned};

/// Convert a string to uppercase following Greek typographic conventions:
/// accented and diaeresis-marked characters lose their diacritics when
/// capitalised (e.g. "ά" → "Α", not "Ά").  Non-Greek characters are
/// uppercased normally via `char::to_uppercase`.
fn to_display_uppercase(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let upper = match c {
            // Lowercase with tonos (acute accent) → plain uppercase
            'ά' => 'Α', 'έ' => 'Ε', 'ή' => 'Η', 'ί' => 'Ι',
            'ό' => 'Ο', 'ύ' => 'Υ', 'ώ' => 'Ω',
            // Lowercase with diaeresis (dialytika) → plain uppercase
            'ϊ' => 'Ι', 'ϋ' => 'Υ',
            // Lowercase with diaeresis + tonos → plain uppercase
            'ΐ' => 'Ι', 'ΰ' => 'Υ',
            // Precomposed uppercase with tonos → plain uppercase
            'Ά' => 'Α', 'Έ' => 'Ε', 'Ή' => 'Η', 'Ί' => 'Ι',
            'Ό' => 'Ο', 'Ύ' => 'Υ', 'Ώ' => 'Ω',
            // Uppercase with diaeresis → plain uppercase
            'Ϊ' => 'Ι', 'Ϋ' => 'Υ',
            // Everything else: standard Unicode uppercase
            other => {
                for ch in other.to_uppercase() {
                    out.push(ch);
                }
                continue;
            }
        };
        out.push(upper);
    }
    out
}

// ─────────────────────────────────────────────────────────────
// ReaderPane
// ─────────────────────────────────────────────────────────────

#[component]
pub fn ReaderPane(selected_article_id: Signal<Option<i64>>, reader_font: ReaderFont) -> Element {
    let feeds_refresh = use_context::<FeedsRefresh>();

    let article_future = use_resource(move || async move {
        let _ = feeds_refresh();
        match selected_article_id() {
            Some(id) => get_article(id).await,
            None => Ok(None),
        }
    });

    // Scroll the reader back to the top whenever the selected article changes.
    use_effect(move || {
        let _ = selected_article_id();
        spawn(async move {
            let _ = document::eval(
                "var el = document.getElementById('reader-pane'); if (el) el.scrollTop = 0;"
            ).await;
        });
    });

    rsx! {
        div {
            id: "reader-pane",
            style: "flex:1; height:100vh; overflow-y:auto; background:var(--bg);",

            match &*article_future.read() {
                // No article selected yet
                None | Some(Ok(None)) => rsx! { ReaderEmpty {} },
                Some(Ok(Some(article))) => rsx! {
                    ReaderContent { key: "{article.id}", article: article.clone(), reader_font }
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
    let mut feeds_refresh = use_context::<FeedsRefresh>();
    let article_id = article.id;
    let mut pin_hovered = use_signal(|| false);

    let mut link_hovered = use_signal(|| false);

    let pin_icon_class = if article.is_pinned { "ph-fill ph-push-pin" } else { "ph ph-push-pin" };
    let pin_color = if article.is_pinned ^ pin_hovered() { "var(--accent)" } else { "var(--text-muted)" };
    let link_color = if link_hovered() { "var(--accent)" } else { "var(--text-muted)" };
    let star_title = if article.is_pinned { "Unpin article" } else { "Pin article" };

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
        // Apply Greek-aware uppercase: tones are dropped in all-caps text.
        to_display_uppercase(&parts.join("  ·  "))
    };

    let body = article.content.unwrap_or_default();
    let link = article.link.clone();

    use_effect(move || {
        spawn(async move {
            let _ = document::eval(r#"
                (function() {
                    var el = document.querySelector('.prose');
                    if (el && window.renderMathInElement) {
                        renderMathInElement(el, {
                            delimiters: [
                                { left: '$$',  right: '$$',  display: true  },
                                { left: '\\[', right: '\\]', display: true  },
                                { left: '\\(', right: '\\)', display: false }
                            ],
                            throwOnError: false
                        });
                    }
                })();
            "#).await;
        });
    });

    rsx! {
        div {
            style: "padding:48px 32px; max-width:calc(72ch + 64px); margin:0 auto;",

            // Feed · author · date (Greek-aware uppercase applied in Rust)
            div {
                style: "font-size:11px; font-weight:600; letter-spacing:0.07em; color:var(--text-muted); margin-bottom:12px;",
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
                    style: "font-size:22px; color:{link_color}; flex-shrink:0; margin-top:4px; user-select:none; text-decoration:none; line-height:1; transition:color 150ms ease;",
                    title: "Open original article",
                    onmouseenter: move |_| link_hovered.set(true),
                    onmouseleave: move |_| link_hovered.set(false),
                    i { class: "ph ph-arrow-square-out", style: "font-size:22px;" }
                }
                span {
                    style: "font-size:22px; color:{pin_color}; cursor:pointer; flex-shrink:0; margin-top:4px; user-select:none; line-height:1; transition:color 150ms ease;",
                    title: "{star_title}",
                    onmouseenter: move |_| pin_hovered.set(true),
                    onmouseleave: move |_| pin_hovered.set(false),
                    onclick: move |_| {
                        spawn(async move {
                            if toggle_article_pinned(article_id).await.is_ok() {
                                feeds_refresh += 1;
                            }
                        });
                    },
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
