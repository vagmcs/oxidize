#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::add_feed_modal::AddFeedModal;
use crate::components::article_list::ArticleList;
use crate::components::article_view::ReaderPane;
use crate::components::edit_category_modal::EditCategoryModal;
use crate::components::edit_feed_modal::EditFeedModal;
use crate::components::settings_modal::{ReaderFont, RetentionPolicy, SettingsModal};
use crate::components::sidebar::Sidebar;
use crate::server_fns::{CategoryDto, FeedDto};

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

    // On first mount, detect the OS colour-scheme so the toggle always knows
    // what the *current* visual state is, even before the user has clicked.
    use_effect(move || {
        let mut theme = theme;
        spawn(async move {
            if theme.peek().is_none() {
                let result = document::eval(
                    "return window.matchMedia('(prefers-color-scheme: dark)').matches",
                )
                .await;
                let os_dark = result.ok().and_then(|v| v.as_bool()).unwrap_or(false);
                // Only write the detected value if the user hasn't clicked yet.
                if theme.peek().is_none() {
                    theme.set(Some(os_dark));
                }
            }
        });
    });

    // is_dark reflects whichever source (signal or OS default) is in effect.
    let is_dark = theme().unwrap_or(false);
    let mut show_settings_modal: Signal<bool> = use_signal(|| false);
    let mut reader_font: Signal<ReaderFont> = use_signal(|| ReaderFont::Nunito);
    let retention: Signal<RetentionPolicy> = use_signal(|| RetentionPolicy::Weekly);
    let show_read: Signal<bool> = use_signal(|| false);

    // Resizable column widths (px)
    let mut sidebar_width: Signal<f64> = use_signal(|| 240.0);
    let mut list_width: Signal<f64> = use_signal(|| 340.0);

    // Drag state: which handle is active + last mouse X
    let mut dragging: Signal<Option<&'static str>> = use_signal(|| None); // "sidebar" | "list"
    let mut drag_start_x: Signal<f64> = use_signal(|| 0.0);
    let mut drag_start_w: Signal<f64> = use_signal(|| 0.0);

    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/style.css") }
        document::Link { rel: "stylesheet", href: "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css" }
        document::Script { src: "https://unpkg.com/@phosphor-icons/web@2.1.1/src/index.js" }
        document::Script { src: "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js" }
        document::Script { src: "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/contrib/auto-render.min.js" }
        document::Script { src: "https://unpkg.com/@highlightjs/cdn-assets@11.10.0/highlight.min.js" }
        document::Script { src: asset!("/assets/prose-links.js") }
        document::Script { src: asset!("/assets/prose-render.js") }

        div {
            class: match theme() { Some(true) => "dark", Some(false) => "light", None => "" },
            style: "display:flex; height:100vh; background:var(--bg); color:var(--text-primary); overflow:hidden; position:relative; --prose-font:{reader_font().css_value()};",

            Sidebar {
                width: sidebar_width(),
                selection: selection(),
                is_dark,
                on_select: move |sel: Selection| {
                    selection.set(sel);
                    selected_article_id.set(None);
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

            // Handle between sidebar and article list
            ResizeHandle {
                is_dragging: dragging() == Some("sidebar"),
                onmousedown: move |x: f64| {
                    dragging.set(Some("sidebar"));
                    drag_start_x.set(x);
                    drag_start_w.set(sidebar_width());
                },
            }

            ArticleList {
                width: list_width(),
                selection,
                selected_article_id: selected_article_id(),
                on_select_article: move |id: i64| selected_article_id.set(Some(id)),
                show_read,
            }

            // Handle between article list and reader
            ResizeHandle {
                is_dragging: dragging() == Some("list"),
                onmousedown: move |x: f64| {
                    dragging.set(Some("list"));
                    drag_start_x.set(x);
                    drag_start_w.set(list_width());
                },
            }

            ReaderPane {
                selected_article_id,
                reader_font: reader_font(),
            }

            // Full-screen overlay that captures mousemove/mouseup during a drag
            if dragging().is_some() {
                div {
                    class: "drag-overlay",
                    onmousemove: move |evt| {
                        let dx = evt.client_coordinates().x as f64 - drag_start_x();
                        match dragging() {
                            Some("sidebar") => {
                                let w = (drag_start_w() + dx).clamp(180.0, 340.0);
                                sidebar_width.set(w);
                            }
                            Some("list") => {
                                let w = (drag_start_w() + dx).clamp(240.0, 500.0);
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

        // Modals rendered outside the flex container so they are never clipped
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
