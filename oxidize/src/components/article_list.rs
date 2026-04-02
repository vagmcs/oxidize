#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::pages::home::{FeedsRefresh, Selection};
use crate::ui_api::{ArticleDto, CategoryDto, PAGE_SIZE, list_articles, list_categories, toggle_article_pinned};
use crate::util::text::to_display_uppercase;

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
    selected_article_id: Signal<Option<i64>>,
    on_select_article: EventHandler<i64>,
    show_read: Signal<bool>,
) -> Element {
    // Subscribe to the global refresh counter so we re-fetch whenever a feed
    // is added — same mechanism used by the sidebar.
    let feeds_refresh = use_context::<FeedsRefresh>();

    let mut all_articles: Signal<Vec<ArticleDto>> = use_signal(Vec::new);
    let mut has_more = use_signal(|| false);
    let mut loading = use_signal(|| false);

    // Reset and fetch page 0 whenever the selection or feeds change.
    use_effect(move || {
        let key = selection_key(&selection());
        let _ = feeds_refresh();

        all_articles.set(Vec::new());
        has_more.set(false);

        spawn(async move {
            loading.set(true);
            if let Ok(page) = list_articles(key, 0).await {
                has_more.set(page.len() == PAGE_SIZE as usize);
                all_articles.set(page);
            }
            loading.set(false);
        });
    });

    // Only needed for the Category header title; categories change rarely
    // (add/edit/delete only) so a single fetch on mount is sufficient.
    let categories_future = use_resource(move || list_categories());

    let categories: Vec<CategoryDto> = match &*categories_future.read() {
        Some(Ok(cats)) => cats.clone(),
        _ => vec![],
    };
    let show_read_now = show_read();
    let articles: Vec<ArticleDto> = all_articles
        .read()
        .iter()
        .filter(|a| show_read_now || !a.is_read || a.is_pinned)
        .cloned()
        .collect();

    // Auto-select the first visible article when the list loads and nothing
    // is currently selected (e.g. after switching feed/category).
    use_effect(move || {
        let show_r = show_read();
        let arts = all_articles.read();
        // peek() — non-reactive, so this effect only re-runs when articles
        // or show_read change, not when selected_article_id changes.
        if selected_article_id.peek().is_none() {
            if let Some(first) = arts.iter().find(|a| show_r || !a.is_read || a.is_pinned) {
                on_select_article.call(first.id);
            }
        }
    });

    let header_title: String = to_display_uppercase(&match &selection() {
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
    });

    rsx! {
        div {
            style: "width:{width}px; min-width:{width}px; height:100vh; overflow-y:auto; background:var(--bg); display:flex; flex-direction:column;",

            // Sticky header
            div {
                style: "padding:16px 16px 12px; position:sticky; top:0; background:var(--bg); z-index:1; display:flex; align-items:center; justify-content:space-between;",
                span {
                    style: "font-size:11px; font-weight:600; letter-spacing:0.08em; color:var(--text-muted);",
                    "{header_title}"
                }
                {
                    let eye_color = if show_read_now { "var(--text-muted)" } else { "var(--accent)" };
                    let eye_title = if show_read_now { "Hide read" } else { "Show read" };
                    let eye_class = if show_read_now { "ph-fill ph-check-circle" } else { "ph ph-check-circle" };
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

            div { style: "flex:1;",
                if loading() && all_articles.read().is_empty() {
                    div {
                        style: "padding:48px 16px; text-align:center; color:var(--text-muted); font-size:13px;",
                        "Loading…"
                    }
                } else if articles.is_empty() {
                    div {
                        style: "padding:48px 16px; text-align:center; color:var(--text-muted); font-size:13px;",
                        "No articles"
                    }
                } else {
                    for article in articles.iter() {
                        ArticleCard {
                            key: "{article.id}",
                            article: article.clone(),
                            is_active: selected_article_id() == Some(article.id),
                            on_select: move |id: i64| on_select_article.call(id),
                        }
                    }

                    if has_more() {
                        div {
                            style: "padding:12px 16px; text-align:center;",
                            button {
                                style: "background:transparent; border:none; cursor:pointer; font-size:12px; color:var(--text-muted);",
                                disabled: loading(),
                                onclick: move |_| {
                                    let key = selection_key(&selection.peek());
                                    let offset = all_articles.peek().len() as i64;
                                    spawn(async move {
                                        loading.set(true);
                                        if let Ok(page) = list_articles(key, offset).await {
                                            has_more.set(page.len() == PAGE_SIZE as usize);
                                            all_articles.write().extend(page);
                                        }
                                        loading.set(false);
                                    });
                                },
                                if loading() { "Loading…" } else { "Load more" }
                            }
                        }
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
    article: ArticleDto,
    is_active: bool,
    on_select: EventHandler<i64>,
) -> Element {
    let article_id = article.id;
    let mut feeds_refresh = use_context::<FeedsRefresh>();
    let mut pin_hovered = use_signal(|| false);
    let card_class = if is_active {
        "article-card-inner active"
    } else {
        "article-card-inner"
    };
    let title_color = if !article.is_read { "var(--text-primary)" } else { "var(--text-muted)" };
    let title_weight = if !article.is_read { "600" } else { "400" };

    rsx! {
        div {
            style: "position:relative; cursor:pointer;",
            onclick: move |_| on_select.call(article_id),

            div {
                class: "{card_class}",
                style: "display:flex; align-items:flex-start; padding:12px 10px; margin:0 6px; gap:10px;",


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

        }
    }
}
