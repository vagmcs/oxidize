#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::add_feed_modal::AddFeedModal;
use crate::components::article_list::ArticleList;
use crate::components::article_view::ReaderPane;
use crate::components::edit_category_modal::EditCategoryModal;
use crate::components::edit_feed_modal::EditFeedModal;
use crate::components::settings_modal::{ReaderFont, RetentionPolicy, SettingsModal};
use crate::components::sidebar::Sidebar;
use crate::ui_api::{CategoryDto, FeedDto, get_settings, refresh_all_feeds, save_settings};

// ─────────────────────────────────────────────────────────────
// Selection state
//
// We track what is currently "selected" in the sidebar with a
// dedicated enum so the semantics are unambiguous:
//
//   Selection::All              → show every article
//   Selection::Starred          → show pinned articles
//   Selection::Category(id)     → show all articles whose feed
//                                 belongs to that category
//   Selection::Feed(id)         → show articles for one feed
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
#[allow(dead_code)]
pub enum Selection {
    All,
    Starred,
    Category(i64),
    Feed(i64),
}

// ─────────────────────────────────────────────────────────────
// FeedsRefresh
//
// A simple counter stored in context.  Any component that adds,
// removes, or renames a feed/category increments this value,
// which causes the sidebar (and any other subscriber) to re-fetch
// the current list from the server.
// ─────────────────────────────────────────────────────────────

/// Increment this signal to trigger a sidebar refresh.
pub type FeedsRefresh = Signal<u32>;

// ─────────────────────────────────────────────────────────────
// App
// ─────────────────────────────────────────────────────────────

#[component]
pub fn App() -> Element {
    let mut selection: Signal<Selection> = use_signal(|| Selection::Starred);
    let mut selected_article_id: Signal<Option<i64>> = use_signal(|| None);
    let mut show_add_feed_modal: Signal<bool> = use_signal(|| false);
    let mut editing_feed: Signal<Option<FeedDto>> = use_signal(|| None);
    let mut editing_category: Signal<Option<CategoryDto>> = use_signal(|| None);
    // Shared refresh counter — increment to make the sidebar re-fetch feeds.
    let mut feeds_refresh: FeedsRefresh = use_context_provider(|| Signal::new(0u32));
    // Theme: None = follow OS, Some(true) = force dark, Some(false) = force light
    let mut theme: Signal<Option<bool>> = use_signal(|| None);
    let mut show_settings_modal: Signal<bool> = use_signal(|| false);
    let mut reader_font: Signal<ReaderFont> = use_signal(|| ReaderFont::Nunito);
    let retention: Signal<RetentionPolicy> = use_signal(|| RetentionPolicy::Weekly);
    let show_read: Signal<bool> = use_signal(|| false);
    let title: Signal<String> = use_signal(|| "Oxidize".to_string());
    let mut show_search_modal: Signal<bool> = use_signal(|| false);

    // Guard that prevents the save effect from firing before settings are loaded.
    let settings_loaded: Signal<bool> = use_signal(|| false);

    // On first mount, load persisted settings from the server and apply them.
    // Falls back to OS colour-scheme detection when no theme has been saved.
    use_effect(move || {
        let mut settings_loaded = settings_loaded;
        let mut reader_font = reader_font;
        let mut retention = retention;
        let mut title = title;
        let mut theme = theme;
        spawn(async move {
            if settings_loaded.peek().to_owned() {
                return;
            }
            match get_settings().await {
                Ok(s) => {
                    reader_font.set(ReaderFont::from_key(&s.font));
                    retention.set(RetentionPolicy::from_key(&s.retention));
                    title.set(s.title);
                    if let Some(ref t) = s.theme {
                        theme.set(Some(t == "dark"));
                    }
                    settings_loaded.set(true);
                    // OS fallback when no theme preference has been saved yet.
                    if s.theme.is_none() {
                        let result = document::eval(
                            "return window.matchMedia('(prefers-color-scheme: dark)').matches",
                        )
                        .await;
                        let os_dark = result.ok().and_then(|v| v.as_bool()).unwrap_or(false);
                        if theme.peek().is_none() {
                            theme.set(Some(os_dark));
                        }
                    }
                }
                Err(_) => {
                    // On DB error keep defaults and fall back to OS detection.
                    settings_loaded.set(true);
                    let result = document::eval(
                        "return window.matchMedia('(prefers-color-scheme: dark)').matches",
                    )
                    .await;
                    let os_dark = result.ok().and_then(|v| v.as_bool()).unwrap_or(false);
                    theme.set(Some(os_dark));
                }
            }
        });
    });

    // Persist settings whenever any preference signal changes (after initial load).
    // All signals are read unconditionally so they are ALL tracked from the very
    // first run — avoiding the early-return subscription gap.
    use_effect(move || {
        let loaded = settings_loaded();
        let font = reader_font().as_str().to_string();
        let ret = retention().as_str().to_string();
        let theme_str = theme().map(|d| if d { "dark" } else { "light" }.to_string());
        let title_str = title();
        if loaded {
            spawn(async move {
                let _ = save_settings(font, ret, theme_str, title_str).await;
            });
        }
    });

    // Auto-refresh: fetch all feeds on mount, then repeat every 15 minutes.
    use_effect(move || {
        let mut feeds_refresh = feeds_refresh;
        spawn(async move {
            loop {
                if refresh_all_feeds().await.is_ok() {
                    feeds_refresh += 1;
                }
                // Sleep 15 minutes between refreshes.
                let _ = document::eval(
                    "await new Promise(r => setTimeout(r, 900000))"
                ).await;
            }
        });
    });

    // Cmd+K (or Ctrl+K) opens the search modal.
    // Registers a one-shot capture-phase listener, awaits the keypress, opens
    // the modal, then loops to register the next one.
    use_effect(move || {
        let mut show_search = show_search_modal;
        spawn(async move {
            loop {
                let _ = document::eval(
                    "return await new Promise(resolve => {
                        const h = (e) => {
                            if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
                                e.preventDefault();
                                document.removeEventListener('keydown', h, true);
                                resolve(true);
                            }
                        };
                        document.addEventListener('keydown', h, true);
                    });",
                )
                .await;
                let current = *show_search.peek();
                show_search.set(!current);
            }
        });
    });

    // is_dark reflects whichever source (signal or OS default) is in effect.
    let is_dark = theme().unwrap_or(false);

    // Resizable column widths (px)
    let mut list_width: Signal<f64> = use_signal(|| 240.0);

    // Drag state: which handle is active + last mouse X
    let mut dragging: Signal<Option<&'static str>> = use_signal(|| None); // "list"
    let mut drag_start_x: Signal<f64> = use_signal(|| 0.0);
    let mut drag_start_w: Signal<f64> = use_signal(|| 0.0);

    rsx! {
        document::Link { rel: "icon", r#type: "image/svg+xml", href: asset!("/assets/favicon.svg") }
        document::Link { rel: "stylesheet", href: asset!("/assets/style.css") }
        document::Link {
            rel: "stylesheet",
            href: "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css",
            integrity: "sha384-nB0miv6/jRmo5UMMR1wu3Gz6NLsoTkbqJghGIsx//Rlm+ZU03BU6SQNC66uf4l5+",
            crossorigin: "anonymous",
        }
        document::Script {
            src: "https://unpkg.com/@phosphor-icons/web@2.1.1/src/index.js",
            integrity: "sha384-cPFV+/abYd3INVFHPmSKpBmcnH+Q+bTZW7dv/EiuShUNPkHyFmRF8PsL7Ibfvunk",
            crossorigin: "anonymous",
        }
        document::Script {
            src: "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js",
            integrity: "sha384-7zkQWkzuo3B5mTepMUcHkMB5jZaolc2xDwL6VFqjFALcbeS9Ggm/Yr2r3Dy4lfFg",
            crossorigin: "anonymous",
        }
        document::Script {
            src: "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/contrib/auto-render.min.js",
            integrity: "sha384-43gviWU0YVjaDtb/GhzOouOXtZMP/7XUzwPTstBeZFe/+rCMvRwr4yROQP43s0Xk",
            crossorigin: "anonymous",
        }
        document::Script {
            src: "https://unpkg.com/@highlightjs/cdn-assets@11.10.0/highlight.min.js",
            integrity: "sha384-GdEWAbCjn+ghjX0gLx7/N1hyTVmPAjdC2OvoAA0RyNcAOhqwtT8qnbCxWle2+uJX",
            crossorigin: "anonymous",
        }
        document::Script { src: asset!("/assets/prose-links.js") }
        document::Script { src: asset!("/assets/prose-render.js") }

        div {
            class: match theme() { Some(true) => "dark", Some(false) => "light", None => "" },
            style: "display:flex; height:100vh; background:var(--bg); color:var(--text-primary); overflow:hidden; position:relative; --prose-font:{reader_font().css_value()};",

            Sidebar {
                width: 240.0,
                selection: selection(),
                is_dark,
                title: title(),
                on_select: move |sel: Selection| {
                    selection.set(sel);
                    selected_article_id.set(None);
                    show_search_modal.set(false);
                },
                on_add_feed: move |_: ()| show_add_feed_modal.set(true),
                on_edit_feed: move |feed: FeedDto| editing_feed.set(Some(feed)),
                on_edit_category: move |cat: CategoryDto| editing_category.set(Some(cat)),
                on_toggle_theme: move |_: ()| {
                    // Read the signal directly so we always get the latest value,
                    // not a stale capture from a previous render.
                    let currently_dark = theme().unwrap_or(false);
                    theme.set(Some(!currently_dark));
                },
                on_open_settings: move |_: ()| show_settings_modal.set(true),
            }

            ReaderPane {
                selected_article_id,
                reader_font: reader_font(),
                show_search: show_search_modal,
                on_search_select: move |id: i64| selected_article_id.set(Some(id)),
            }

            // Handle between reader and article list
            ResizeHandle {
                is_dragging: dragging() == Some("list"),
                onmousedown: move |x: f64| {
                    dragging.set(Some("list"));
                    drag_start_x.set(x);
                    drag_start_w.set(list_width());
                },
            }

            ArticleList {
                width: list_width(),
                selection,
                selected_article_id,
                on_select_article: move |id: i64| {
                    selected_article_id.set(Some(id));
                    show_search_modal.set(false);
                },
                show_read,
            }

            // Full-screen overlay that captures mousemove/mouseup during a drag
            if dragging().is_some() {
                div {
                    class: "drag-overlay",
                    onmousemove: move |evt| {
                        let dx = evt.client_coordinates().x as f64 - drag_start_x();
                        match dragging() {
                            Some("list") => {
                                let w = (drag_start_w() - dx).clamp(240.0, 500.0);
                                list_width.set(w);
                            }
                            _ => {}
                        }
                    },
                    onmouseup: move |_| dragging.set(None),
                    // Also cancel if the mouse leaves the window
                    onmouseleave: move |_| dragging.set(None),
                }
            }
        }

        if show_add_feed_modal() {
            AddFeedModal {
                on_close: move |_: ()| show_add_feed_modal.set(false),
                on_feed_added: move |_: ()| {
                    show_add_feed_modal.set(false);
                    // Bump the refresh counter so the sidebar reloads.
                    feeds_refresh += 1;
                },
            }
        }
        if let Some(feed) = editing_feed() {
            EditFeedModal {
                feed,
                on_close: move |_: ()| editing_feed.set(None),
                on_saved: move |_: ()| {
                    editing_feed.set(None);
                    feeds_refresh += 1;
                },
                on_deleted: move |_: ()| {
                    editing_feed.set(None);
                    // If we were viewing the deleted feed, reset to Starred.
                    if matches!(selection(), Selection::Feed(_)) {
                        selection.set(Selection::Starred);
                        selected_article_id.set(None);
                    }
                    feeds_refresh += 1;
                },
            }
        }
        if let Some(cat) = editing_category() {
            EditCategoryModal {
                category: cat,
                on_close: move |_: ()| editing_category.set(None),
                on_saved: move |_: ()| {
                    editing_category.set(None);
                    feeds_refresh += 1;
                },
                on_deleted: move |_: ()| {
                    editing_category.set(None);
                    // If we were viewing the deleted category, reset to Starred.
                    if matches!(selection(), Selection::Category(_)) {
                        selection.set(Selection::Starred);
                        selected_article_id.set(None);
                    }
                    feeds_refresh += 1;
                },
            }
        }
        if show_settings_modal() {
            SettingsModal {
                reader_font: reader_font(),
                on_change_font: move |f: ReaderFont| reader_font.set(f),
                retention,
                title,
                on_close: move |_: ()| show_settings_modal.set(false),
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// ResizeHandle
// ─────────────────────────────────────────────────────────────

#[component]
fn ResizeHandle(is_dragging: bool, onmousedown: EventHandler<f64>) -> Element {
    let class = if is_dragging {
        "resize-handle dragging"
    } else {
        "resize-handle"
    };
    rsx! {
        div {
            class: "{class}",
            onmousedown: move |evt| {
                evt.prevent_default();
                onmousedown.call(evt.client_coordinates().x as f64);
            },
        }
    }
}
