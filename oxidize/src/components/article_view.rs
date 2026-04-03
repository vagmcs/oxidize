#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::search_modal::SearchBar;
use crate::components::settings_modal::ReaderFont;
use crate::pages::home::FeedsRefresh;
use crate::ui_api::{ArticleDto, SearchResultDto, export_article_markdown, get_article, mark_article_read, mark_article_unread, search_articles, toggle_article_pinned};
use crate::util::text::to_display_uppercase;

// ─────────────────────────────────────────────────────────────
// ReaderPane
// ─────────────────────────────────────────────────────────────

#[component]
pub fn ReaderPane(
    selected_article_id: Signal<Option<i64>>,
    reader_font: ReaderFont,
    show_search: Signal<bool>,
    on_search_select: EventHandler<i64>,
) -> Element {
    let article_future = use_resource(move || async move {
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

    // Query owned here so results can be rendered outside the overflow-hidden
    // animation wrapper as an overlay.
    let mut search_query = use_signal(String::new);
    let mut debounced_query = use_signal(String::new);
    let mut selected_idx: Signal<Option<usize>> = use_signal(|| None);

    // Reset selection whenever the query changes.
    use_effect(move || {
        let _ = search_query();
        selected_idx.set(None);
    });

    // Debounce: propagate to debounced_query after 300 ms of inactivity.
    // Empty queries are applied immediately so clearing the bar hides results at once.
    use_effect(move || {
        let query = search_query();
        if query.trim().is_empty() {
            debounced_query.set(String::new());
            return;
        }
        spawn(async move {
            let _ = document::eval("await new Promise(r => setTimeout(r, 300))").await;
            if *search_query.peek() == query {
                debounced_query.set(query);
            }
        });
    });

    let search_results = use_resource(move || async move {
        search_articles(debounced_query()).await
    });

    // `search_mounted` trails `show_search` on close so the CSS collapse
    // animation has content to animate against.
    let mut search_mounted = use_signal(|| false);
    use_effect(move || {
        if show_search() {
            search_mounted.set(true);
        } else {
            // Reset query immediately so results are gone before bar collapses.
            search_query.set(String::new());
            spawn(async move {
                let _ = document::eval("await new Promise(r => setTimeout(r, 220))").await;
                search_mounted.set(false);
            });
        }
    });

    let search_wrap_class = if show_search() { "reader-search-wrap open" } else { "reader-search-wrap" };

    let results: Vec<SearchResultDto> = match &*search_results.read() {
        Some(Ok(v)) if show_search() => v.clone(),
        _ => vec![],
    };
    let pending = debounced_query() != search_query();
    let is_loading = !search_query().trim().is_empty()
        && (pending || search_results.read().is_none());
    let is_empty = !pending
        && matches!(&*search_results.read(), Some(Ok(v)) if v.is_empty())
        && !search_query().trim().is_empty();

    rsx! {
        // Outer container gives us a positioned context for the results overlay
        // without clipping the scroll area.
        div {
            style: "flex:1; position:relative; display:flex; flex-direction:column; overflow:hidden;",

            // Animated input bar — in flow, pushes article down.
            div { class: "{search_wrap_class}",
                div { class: "reader-search-inner",
                    if search_mounted() {
                        {
                            let confirm_results = results.clone();
                            rsx! {
                                SearchBar {
                                    query: search_query,
                                    on_close: move |_| show_search.set(false),
                                    selected_idx,
                                    results_count: results.len(),
                                    on_confirm: move |_| {
                                        if let Some(idx) = selected_idx() {
                                            if let Some(item) = confirm_results.get(idx) {
                                                on_search_select.call(item.id);
                                                show_search.set(false);
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }

            // Article scroll area.
            div {
                id: "reader-pane",
                style: "flex:1; overflow-y:auto; background:var(--bg);",
                onscroll: move |_| show_search.set(false),

                match &*article_future.read() {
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

            // Results overlay — absolutely positioned over the article, never
            // participates in the flow so it doesn't push content down.
            if show_search() && (is_loading || is_empty || !results.is_empty()) {
                div { class: "reader-results-overlay",
                    div { class: "reader-search-results-inner",
                        if is_loading {
                            div { class: "search-status", "Searching…" }
                        } else if is_empty {
                            div { class: "search-status", "No results" }
                        } else {
                            for (i, item) in results.iter().enumerate() {
                                {
                                    let id = item.id;
                                    let on_search_select = on_search_select;
                                    let is_active = selected_idx() == Some(i);
                                    let item_class = if is_active {
                                        "search-result-item active"
                                    } else {
                                        "search-result-item"
                                    };
                                    rsx! {
                                        div {
                                            class: "{item_class}",
                                            onclick: move |_| {
                                                on_search_select.call(id);
                                                show_search.set(false);
                                            },
                                            span { class: "search-result-title", "{item.title}" }
                                            span { class: "search-result-meta",
                                                "{item.feed_title} · {item.age}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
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
            style: "height:100%;",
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
    let mut archive_hovered = use_signal(|| false);
    let mut link_hovered = use_signal(|| false);
    let mut export_hovered = use_signal(|| false);

    let is_archived = article.is_read;
    let pin_icon_class = if article.is_pinned { "ph-fill ph-push-pin" } else { "ph ph-push-pin" };
    let pin_color = if article.is_pinned ^ pin_hovered() { "var(--accent)" } else { "var(--text-muted)" };
    let archive_icon_class = if is_archived { "ph-fill ph-check-circle" } else { "ph ph-check-circle" };
    let archive_color = if is_archived ^ archive_hovered() { "var(--accent)" } else { "var(--text-muted)" };
    let export_color = if export_hovered() { "var(--accent)" } else { "var(--text-muted)" };
    let archive_title = if is_archived { "Mark as unread" } else { "Mark as read" };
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

    let title_for_export = article.title.clone();
    let body = article.content.unwrap_or_default();
    let link = article.link.clone();

    use_effect(move || {
        spawn(async move {
            let _ = document::eval("if (window.renderProse) renderProse();").await;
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
                    style: "font-size:22px; color:{archive_color}; cursor:pointer; flex-shrink:0; margin-top:4px; user-select:none; line-height:1; transition:color 150ms ease;",
                    title: "{archive_title}",
                    onmouseenter: move |_| archive_hovered.set(true),
                    onmouseleave: move |_| archive_hovered.set(false),
                    onclick: move |_| {
                        spawn(async move {
                            let ok = if is_archived {
                                mark_article_unread(article_id).await.is_ok()
                            } else {
                                mark_article_read(article_id).await.is_ok()
                            };
                            if ok { feeds_refresh += 1; }
                        });
                    },
                    i { class: "{archive_icon_class}", style: "font-size:22px;" }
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
                span {
                    style: "font-size:22px; color:{export_color}; cursor:pointer; flex-shrink:0; margin-top:4px; user-select:none; line-height:1; transition:color 150ms ease;",
                    title: "Export as Markdown",
                    onmouseenter: move |_| export_hovered.set(true),
                    onmouseleave: move |_| export_hovered.set(false),
                    onclick: move |_| {
                        let title = title_for_export.clone();
                        spawn(async move {
                            if let Ok(markdown) = export_article_markdown(article_id).await {
                                let js_content = markdown
                                    .replace('\\', "\\\\")
                                    .replace('`', "\\`")
                                    .replace("${", "\\${");
                                let safe_title = title
                                    .chars()
                                    .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '-' })
                                    .collect::<String>();
                                let js = format!(
                                    "const b=new Blob([`{content}`],{{type:'text/markdown'}});const u=URL.createObjectURL(b);const a=document.createElement('a');a.href=u;a.download=`{filename}.md`;document.body.appendChild(a);a.click();document.body.removeChild(a);URL.revokeObjectURL(u);",
                                    content = js_content,
                                    filename = safe_title
                                );
                                let _ = document::eval(&js).await;
                            }
                        });
                    },
                    i { class: "ph ph-download-simple", style: "font-size:22px;" }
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
