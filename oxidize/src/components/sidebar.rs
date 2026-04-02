#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::pages::home::{FeedsRefresh, Selection};
use std::collections::HashMap;

use crate::ui_api::{CategoryDto, FeedDto, list_categories, list_feeds};


// ─────────────────────────────────────────────────────────────
// Style helpers
// ─────────────────────────────────────────────────────────────

pub fn nav_class(active: bool) -> &'static str {
    if active { "nav-row active" } else { "nav-row" }
}

pub fn nav_color(active: bool) -> &'static str {
    if active {
        "var(--text-primary)"
    } else {
        "var(--text-primary)"
    }
}

// ─────────────────────────────────────────────────────────────
// Sidebar
// ─────────────────────────────────────────────────────────────

#[component]
pub fn Sidebar(
    width: f64,
    selection: Selection,
    is_dark: bool,
    title: String,
    on_select: EventHandler<Selection>,
    on_add_feed: EventHandler<()>,
    on_edit_feed: EventHandler<FeedDto>,
    on_edit_category: EventHandler<CategoryDto>,
    on_toggle_theme: EventHandler<()>,
    on_open_settings: EventHandler<()>,
) -> Element {
    // Subscribe to the global refresh counter so we re-fetch whenever a feed
    // is added or removed.
    let feeds_refresh = use_context::<FeedsRefresh>();

    // Re-run these resources whenever feeds_refresh changes.
    let categories_future = use_resource(move || {
        let _ = feeds_refresh();
        list_categories()
    });
    let feeds_future = use_resource(move || {
        let _ = feeds_refresh();
        list_feeds()
    });

    let categories: Vec<CategoryDto> = match &*categories_future.read() {
        Some(Ok(cats)) => cats.clone(),
        _ => vec![],
    };
    let feeds: Vec<FeedDto> = match &*feeds_future.read() {
        Some(Ok(fs)) => fs.clone(),
        _ => vec![],
    };

    // Group feeds by category once so each SidebarCategory receives only its own feeds.
    let mut feeds_by_cat: HashMap<i64, Vec<FeedDto>> = HashMap::new();
    for feed in feeds {
        feeds_by_cat.entry(feed.category_id).or_default().push(feed);
    }

    let is_pinned_active = selection == Selection::Starred;
    let collapsed: Signal<Vec<i64>> = use_signal(Vec::new);
    let theme_icon_class = if is_dark { "ph ph-sun" } else { "ph ph-moon" };
    let theme_title = if is_dark {
        "Switch to light mode"
    } else {
        "Switch to dark mode"
    };

    rsx! {
        div {
            style: "width:{width}px; min-width:{width}px; height:100vh; overflow-y:auto; background:var(--bg); display:flex; flex-direction:column;",

            // App title row + theme toggle
            div {
                style: "padding:20px 16px 12px; display:flex; align-items:center; justify-content:space-between;",
                span {
                    style: "font-family:'UnifrakturMaguntia',serif; font-size:28px; font-weight:400; color:var(--text-primary); letter-spacing:0.05em;",
                    "{title}"
                }
                div {
                    style: "display:flex; align-items:center; gap:4px;",
                    button {
                        title: "Add Feed",
                        class: "sidebar-icon-btn",
                        onclick: move |_| on_add_feed.call(()),
                        i { class: "ph ph-plus" }
                    }
                    button {
                        title: "{theme_title}",
                        class: "sidebar-icon-btn",
                        onclick: move |_| on_toggle_theme.call(()),
                        i { class: "{theme_icon_class}" }
                    }
                    button {
                        title: "Settings",
                        class: "sidebar-icon-btn",
                        onclick: move |_| on_open_settings.call(()),
                        i { class: "ph ph-sliders-horizontal" }
                    }
                }
            }
            div { style: "height:1px; background:var(--border); margin:0 16px;" }

            div { style: "padding:8px 0; flex:1;",

                // Starred
                div {
                    class: "nav-row",
                    class: "{nav_class(is_pinned_active)}",
                    style: "display:flex; align-items:center; gap:6px; padding:7px 16px; cursor:pointer; border-radius:6px; margin:0 6px;",
                    onclick: move |_| on_select.call(Selection::Starred),
                    i { class: "ph ph-push-pin", style: "font-size:14px; color:{nav_color(is_pinned_active)};" }
                    span { style: "font-size:13px; font-weight:500; color:{nav_color(is_pinned_active)};", "Pinned" }
                }

                div { style: "height:1px; background:var(--border); margin:8px 16px;" }

                // Loading / error state for categories
                match &*categories_future.read() {
                    None => rsx! {
                        div {
                            style: "padding:12px 16px; font-size:12px; color:var(--text-muted);",
                            "Loading…"
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div {
                            style: "padding:12px 16px; font-size:12px; color:#ef4444;",
                            "Error: {e}"
                        }
                    },
                    Some(Ok(_)) => rsx! {
                        // Categories
                        for cat in categories.iter() {
                            SidebarCategory {
                                key: "{cat.id}",
                                cat_id: cat.id,
                                cat_name: cat.name.clone(),
                                feeds: feeds_by_cat.get(&cat.id).cloned().unwrap_or_default(),
                                selection: selection.clone(),
                                collapsed,
                                on_select,
                                on_edit_feed,
                                on_edit_category,
                            }
                        }
                    },
                }
            }

        }
    }
}

// ─────────────────────────────────────────────────────────────
// SidebarCategory
// ─────────────────────────────────────────────────────────────

#[component]
fn SidebarCategory(
    cat_id: i64,
    cat_name: String,
    feeds: Vec<FeedDto>,
    selection: Selection,
    collapsed: Signal<Vec<i64>>,
    on_select: EventHandler<Selection>,
    on_edit_feed: EventHandler<FeedDto>,
    on_edit_category: EventHandler<CategoryDto>,
) -> Element {
    let cat_unread: i64 = feeds.iter().map(|f| f.unread_count).sum();

    let is_collapsed = collapsed.read().contains(&cat_id);
    let arrow_class = if is_collapsed {
        "ph ph-caret-right"
    } else {
        "ph ph-caret-down"
    };
    let is_cat_active = selection == Selection::Category(cat_id);
    let mut hovered = use_signal(|| false);
    let mut edit_hovered = use_signal(|| false);
    let edit_icon_opacity = if hovered() { "1" } else { "0" };
    let edit_icon_color = if edit_hovered() { "var(--text-primary)" } else { "var(--text-muted)" };

    rsx! {
        // Category header — clicking selects the whole category
        div {
            class: "nav-row",
            class: "{nav_class(is_cat_active)}",
            style: "display:flex; align-items:center; justify-content:space-between; padding:6px 8px 6px 16px; cursor:pointer; user-select:none; border-radius:6px; margin:0 6px;",
            onclick: move |_| on_select.call(Selection::Category(cat_id)),
            onmouseenter: move |_| hovered.set(true),
            onmouseleave: move |_| hovered.set(false),

            div {
                style: "display:flex; align-items:center; gap:6px; flex:1; min-width:0;",
                // Collapse/expand chevron — stops propagation so it doesn't also fire the category select
                span {
                    style: "font-size:12px; color:var(--text-muted); padding:2px 4px; display:flex; align-items:center;",
                    onclick: move |evt| {
                        evt.stop_propagation();
                        let mut list = collapsed.read().clone();
                        if list.contains(&cat_id) {
                            list.retain(|&x| x != cat_id);
                        } else {
                            list.push(cat_id);
                        }
                        *collapsed.write() = list;
                    },
                    i { class: "{arrow_class}" }
                }
                span {
                    style: "font-size:11px; font-weight:600; letter-spacing:0.06em; text-transform:uppercase; color:{nav_color(is_cat_active)}; white-space:nowrap; overflow:hidden; text-overflow:ellipsis;",
                    "{cat_name}"
                }
            }
            if cat_unread > 0 {
                span {
                    style: "flex-shrink:0; font-size:10px; font-weight:600; color:var(--text-secondary); background:rgba(255,255,255,0.08); border-radius:10px; padding:1px 6px; line-height:1.6; margin-right:2px;",
                    "{cat_unread}"
                }
            }
            button {
                title: "Edit category",
                style: "flex-shrink:0; background:transparent; border:none; cursor:pointer; padding:2px 4px; color:{edit_icon_color}; font-size:13px; line-height:1; border-radius:4px; opacity:{edit_icon_opacity}; transition:opacity 0.15s, color 0.1s;",
                onmouseenter: move |_| edit_hovered.set(true),
                onmouseleave: move |_| edit_hovered.set(false),
                onclick: {
                    let cat = CategoryDto { id: cat_id, name: cat_name.clone() };
                    move |evt: Event<MouseData>| {
                        evt.stop_propagation();
                        on_edit_category.call(cat.clone());
                    }
                },
                i { class: "ph ph-pencil-simple" }
            }
        }

        // Feed rows (only when not collapsed)
        if !is_collapsed {
            for feed in feeds.iter() {
                SidebarFeedRow {
                    key: "{feed.id}",
                    feed: feed.clone(),
                    selection: selection.clone(),
                    on_select,
                    on_edit_feed,
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// SidebarFeedRow
// ─────────────────────────────────────────────────────────────

#[component]
fn SidebarFeedRow(
    feed: FeedDto,
    selection: Selection,
    on_select: EventHandler<Selection>,
    on_edit_feed: EventHandler<FeedDto>,
) -> Element {
    let feed_id = feed.id;
    let is_active = selection == Selection::Feed(feed_id);
    let mut hovered = use_signal(|| false);
    let mut edit_hovered = use_signal(|| false);

    let edit_icon_opacity = if hovered() { "1" } else { "0" };
    let edit_icon_color = if edit_hovered() { "var(--text-primary)" } else { "var(--text-muted)" };
    let feed_color = if is_active {
        "var(--text-primary)"
    } else if feed.unread_count > 0 {
        "var(--text-primary)"
    } else {
        "var(--text-muted)"
    };

    rsx! {
        div {
            class: "nav-row",
            class: "{nav_class(is_active)}",
            style: "display:flex; align-items:center; justify-content:space-between; padding:6px 8px 6px 32px; cursor:pointer; border-radius:6px; margin:0 6px;",
            onclick: move |_| on_select.call(Selection::Feed(feed_id)),
            onmouseenter: move |_| hovered.set(true),
            onmouseleave: move |_| hovered.set(false),
            span {
                style: "font-size:13px; color:{feed_color}; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; flex:1; min-width:0;",
                "{feed.title}"
            }
            if let Some(err) = &feed.last_error {
                i {
                    class: "ph-fill ph-warning-circle",
                    title: "{err}",
                    style: "flex-shrink:0; font-size:13px; color:#ef4444; margin-right:2px;",
                }
            }
            button {
                title: "Edit feed",
                style: "flex-shrink:0; background:transparent; border:none; cursor:pointer; padding:2px 4px; color:{edit_icon_color}; font-size:13px; line-height:1; border-radius:4px; opacity:{edit_icon_opacity}; transition:opacity 0.15s, color 0.1s;",
                onmouseenter: move |_| edit_hovered.set(true),
                onmouseleave: move |_| edit_hovered.set(false),
                onclick: {
                    let feed = feed.clone();
                    move |evt: Event<MouseData>| {
                        evt.stop_propagation();
                        on_edit_feed.call(feed.clone());
                    }
                },
                i { class: "ph ph-pencil-simple" }
            }
        }
    }
}
