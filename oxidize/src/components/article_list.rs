#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::pages::home::{FeedsRefresh, Selection};
use crate::server_fns::{ArticleDto, CategoryDto, list_articles, list_categories, mark_article_read, refresh_all_feeds, refresh_feed, toggle_article_pinned};

fn selection_key(s: &Selection) -> String {
    match s {
        Selection::All => "all".to_string(),
        Selection::Starred => "starred".to_string(),
        Selection::Feed(id) => format!("feed:{id}"),
        Selection::Category(id) => format!("category:{id}"),
    }
}

// ─────────────────────────────────────────────────────────────
// ArticleList
// ─────────────────────────────────────────────────────────────

#[component]
pub fn ArticleList(
    width: f64,
    // Accepts the Signal directly so use_resource can track it reactively.
    // Passing the resolved value (Selection) would capture a stale key in the
    // closure and never re-run when the selection changes.
    selection: Signal<Selection>,
    selected_article_id: Option<i64>,
    on_select_article: EventHandler<i64>,
    show_read: Signal<bool>,
) -> Element {
    // Subscribe to the global refresh counter so we re-fetch whenever a feed
    // is added — same mechanism used by the sidebar.
    let feeds_refresh = use_context::<FeedsRefresh>();

    let articles_future = use_resource(move || {
        let _ = feeds_refresh(); // re-run on feed changes
        let key = selection_key(&selection()); // reading the signal — reactive
        async move { list_articles(key, 0).await }
    });

    // Only needed for the Category header title; reuse the same refresh signal.
    let categories_future = use_resource(move || {
        let _ = feeds_refresh();
        list_categories()
    });

    let categories: Vec<CategoryDto> = match &*categories_future.read() {
        Some(Ok(cats)) => cats.clone(),
        _ => vec![],
    };
    let show_read_now = show_read();
    let articles: Vec<ArticleDto> = match &*articles_future.read() {
        Some(Ok(arts)) => arts
            .iter()
            .filter(|a| show_read_now || !a.is_read || a.is_pinned)
            .cloned()
            .collect(),
        _ => vec![],
    };

    // Derive a human-readable header title.
    // For Feed selections, derive the name from the first loaded article's
    // feed_title to avoid an extra network call.
    let header_title: String = match &selection() {
        Selection::All => "All Feeds".to_string(),
        Selection::Starred => "Pinned".to_string(),
        Selection::Category(cat_id) => categories
            .iter()
            .find(|c| c.id == *cat_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Category".to_string()),
        Selection::Feed(_) => articles
            .first()
            .map(|a| a.feed_title.clone())
            .unwrap_or_else(|| "Feed".to_string()),
    };

    let mut refreshing: Signal<bool> = use_signal(|| false);
    let mut feeds_refresh_writer = use_context::<FeedsRefresh>();

    rsx! {
        div {
            style: "width:{width}px; min-width:{width}px; height:100vh; overflow-y:auto; background:var(--bg); display:flex; flex-direction:column;",

            // Sticky header
            div {
                style: "padding:16px 16px 12px; position:sticky; top:0; background:var(--bg); z-index:1; border-bottom:1px solid var(--border); display:flex; align-items:center; justify-content:space-between;",
                span {
                    style: "font-size:11px; font-weight:600; letter-spacing:0.08em; text-transform:uppercase; color:var(--text-muted);",
                    "{header_title}"
                }
                div {
                    style: "display:flex; align-items:center; gap:2px;",
                    {
                        let refresh_color = if refreshing() { "var(--accent)" } else { "var(--text-muted)" };
                        let refresh_title = if refreshing() { "Refreshing…" } else { "Refresh feed" };
                        let current_selection = selection();
                        rsx! {
                            button {
                                title: "{refresh_title}",
                                disabled: refreshing(),
                                style: "background:transparent; border:none; cursor:pointer; font-size:14px; color:{refresh_color}; padding:2px 4px; line-height:1;",
                                onclick: move |_| {
                                    let sel = current_selection.clone();
                                    spawn(async move {
                                        refreshing.set(true);
                                        let result = match &sel {
                                            Selection::Feed(id) => refresh_feed(*id).await.map(|_| ()),
                                            _ => refresh_all_feeds().await.map(|_| ()),
                                        };
                                        refreshing.set(false);
                                        if result.is_ok() {
                                            feeds_refresh_writer += 1;
                                        }
                                    });
                                },
                                i { class: "ph ph-arrows-clockwise" }
                            }
                        }
                    }
                    {
                        let eye_color = if show_read_now { "var(--text-muted)" } else { "var(--accent)" };
                        let eye_title = if show_read_now { "Hide read articles" } else { "Show read articles" };
                        let eye_class = if show_read_now { "ph ph-eye" } else { "ph ph-eye-slash" };
                        rsx! {
                            button {
                                title: "{eye_title}",
                                style: "background:transparent; border:none; cursor:pointer; font-size:14px; color:{eye_color}; padding:2px 4px; line-height:1;",
                                onclick: move |_| show_read.set(!show_read()),
                                i { class: "{eye_class}" }
                            }
                        }
                    }
                }
            }

            div { style: "flex:1;",
                match &*articles_future.read() {
                    None => rsx! {
                        div {
                            style: "padding:48px 16px; text-align:center; color:var(--text-muted); font-size:13px;",
                            "Loading…"
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div {
                            style: "padding:48px 16px; text-align:center; color:#ef4444; font-size:13px;",
                            "Error: {e}"
                        }
                    },
                    Some(Ok(_)) => rsx! {
                        if articles.is_empty() {
                            div {
                                style: "padding:48px 16px; text-align:center; color:var(--text-muted); font-size:13px;",
                                "No articles"
                            }
                        }

                        for (i, article) in articles.iter().enumerate() {
                            ArticleCard {
                                key: "{article.id}",
                                article: article.clone(),
                                is_active: selected_article_id == Some(article.id),
                                show_divider: i < articles.len() - 1,
                                on_select: move |id: i64| on_select_article.call(id),
                            }
                        }
                    },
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
    article: ArticleDto,
    is_active: bool,
    show_divider: bool,
    on_select: EventHandler<i64>,
) -> Element {
    let article_id = article.id;
    let mut feeds_refresh = use_context::<FeedsRefresh>();
    let mut pin_hovered = use_signal(|| false);
    let card_bg = if is_active {
        "rgba(217,119,6,0.08)"
    } else {
        "transparent"
    };
    let dot_bg = if !article.is_read { "var(--accent)" } else { "transparent" };
    let title_color = if !article.is_read { "var(--text-primary)" } else { "var(--text-muted)" };
    let title_weight = if !article.is_read { "600" } else { "400" };

    rsx! {
        div {
            style: "position:relative; cursor:pointer;",
            onclick: move |_| {
                on_select.call(article_id);
                if !article.is_read {
                    spawn(async move {
                        if mark_article_read(article_id).await.is_ok() {
                            feeds_refresh += 1;
                        }
                    });
                }
            },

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
                        style: "font-size:13px; font-weight:{title_weight}; color:{title_color}; line-height:1.4; margin-bottom:4px;",
                        title: "{article.title}",
                        "{article.title}"
                    }
                    div {
                        style: "display:flex; align-items:center; justify-content:space-between; gap:8px;",
                        span {
                            style: "font-size:11px; color:var(--text-muted); white-space:nowrap; overflow:hidden; text-overflow:ellipsis;",
                            "{article.feed_title} · {article.age}"
                        }
                        {
                            let pin_icon = if article.is_pinned { "ph-fill ph-push-pin" } else { "ph ph-push-pin" };
                            let pin_color = if article.is_pinned ^ pin_hovered() { "var(--accent)" } else { "var(--text-muted)" };
                            rsx! {
                                i {
                                    class: "{pin_icon}",
                                    style: "font-size:13px; color:{pin_color}; flex-shrink:0; transition:color 150ms ease; cursor:pointer;",
                                    onmouseenter: move |_| pin_hovered.set(true),
                                    onmouseleave: move |_| pin_hovered.set(false),
                                    onclick: move |e| {
                                        e.stop_propagation();
                                        spawn(async move {
                                            if toggle_article_pinned(article_id).await.is_ok() {
                                                feeds_refresh += 1;
                                            }
                                        });
                                    },
                                }
                            }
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
