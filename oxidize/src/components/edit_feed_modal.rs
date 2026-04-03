#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::ui_api::{
    CategoryDto, FeedDto, create_category, delete_feed, friendly_error, list_categories,
    update_feed,
};

// ─────────────────────────────────────────────────────────────
// CategoryChoice
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
enum CategoryChoice {
    Existing(i64),
    New,
}

// ─────────────────────────────────────────────────────────────
// ModalState
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
enum ModalState {
    Idle,
    Saving,
    Error(String),
}

// ─────────────────────────────────────────────────────────────
// EditFeedModal
// ─────────────────────────────────────────────────────────────

#[component]
pub fn EditFeedModal(
    feed: FeedDto,
    on_close: EventHandler<()>,
    on_saved: EventHandler<()>,
    on_deleted: EventHandler<()>,
) -> Element {
    let feed_id = feed.id;
    let feed_url = feed.url.clone();

    let mut title_value: Signal<String> = use_signal(|| feed.title.clone());
    let mut cat_choice: Signal<CategoryChoice> =
        use_signal(|| CategoryChoice::Existing(feed.category_id));
    let mut new_cat_name: Signal<String> = use_signal(String::new);
    let mut modal_state: Signal<ModalState> = use_signal(|| ModalState::Idle);

    use_effect(move || {
        spawn(async {
            let _ = document::eval(
                "setTimeout(() => document.getElementById('edit-feed-title')?.focus(), 0)",
            )
            .await;
        });
    });

    use_effect(move || {
        spawn(async move {
            let _ = document::eval(
                "return await new Promise(resolve => {
                    const h = (e) => {
                        if (e.key === 'Escape') {
                            e.preventDefault();
                            document.removeEventListener('keydown', h, true);
                            resolve(true);
                        }
                    };
                    document.addEventListener('keydown', h, true);
                });",
            )
            .await;
            on_close.call(());
        });
    });

    let categories_future = use_resource(list_categories);
    let categories: Vec<CategoryDto> = match &*categories_future.read() {
        Some(Ok(cats)) => cats.clone(),
        _ => vec![],
    };

    let is_busy = matches!(modal_state(), ModalState::Saving);
    let input_opacity = if is_busy { "0.6" } else { "1" };

    // ── Save handler ──────────────────────────────────────────
    let mut do_save = move || {
        let title = title_value().trim().to_string();
        if title.is_empty() {
            modal_state.set(ModalState::Error("Title cannot be empty.".to_string()));
            return;
        }
        let choice = cat_choice();
        if choice == CategoryChoice::New && new_cat_name().trim().is_empty() {
            modal_state.set(ModalState::Error(
                "Please enter a name for the new category.".to_string(),
            ));
            return;
        }
        modal_state.set(ModalState::Saving);
        spawn(async move {
            // Resolve category id — create a new one if needed.
            let category_id = match choice {
                CategoryChoice::Existing(id) => id,
                CategoryChoice::New => {
                    match create_category(new_cat_name().trim().to_string()).await {
                        Ok(cat) => cat.id,
                        Err(e) => {
                            modal_state.set(ModalState::Error(friendly_error(&e)));
                            return;
                        }
                    }
                }
            };
            match update_feed(feed_id, title, category_id).await {
                Ok(_) => on_saved.call(()),
                Err(e) => modal_state.set(ModalState::Error(friendly_error(&e))),
            }
        });
    };
    let handle_save = move |_| do_save();

    // ── Delete handler ────────────────────────────────────────
    let handle_delete = move |_| {
        spawn(async move {
            match delete_feed(feed_id).await {
                Ok(_) => on_deleted.call(()),
                Err(e) => modal_state.set(ModalState::Error(friendly_error(&e))),
            }
        });
    };

    rsx! {
        div {
            style: "position:fixed; inset:0; background:rgba(0,0,0,0.55); display:flex; align-items:center; justify-content:center; z-index:1000; isolation:isolate;",
            onclick: move |_| {
                if !is_busy {
                    on_close.call(());
                }
            },
            onkeydown: move |evt| {
                if evt.key() == Key::Enter && !is_busy {
                    do_save();
                }
            },

            div {
                style: "position:relative; z-index:1001; background:var(--surface); border:1px solid var(--border); border-radius:16px; width:440px; padding:32px; display:flex; flex-direction:column; gap:20px; box-shadow:0 24px 64px rgba(0,0,0,0.45);",
                onclick: move |evt| evt.stop_propagation(),

                // ── URL (read-only + copy) ────────────────────
                div { style: "display:flex; align-items:center; gap:8px;",
                    input {
                        r#type: "text",
                        value: "{feed_url}",
                        readonly: true,
                        style: "flex:1; padding:9px 12px; border:1px solid var(--border); border-radius:8px; background:var(--bg); color:var(--text-muted); font-size:13px; box-sizing:border-box; cursor:default; pointer-events:none;",
                    }
                    button {
                        title: "Copy URL",
                        class: "copy-url-btn",
                        onclick: {
                            let url = feed_url.clone();
                            move |_| {
                                let url = url.clone();
                                spawn(async move {
                                    let _ = document::eval(
                                        &format!("navigator.clipboard.writeText({:?})", url)
                                    ).await;
                                });
                            }
                        },
                        i { class: "ph ph-copy" }
                    }
                }

                // ── Title ─────────────────────────────────────
                div { style: "display:flex; flex-direction:column; gap:6px;",
                    label {
                        r#for: "edit-feed-title",
                        style: "font-size:12px; font-weight:500; color:var(--text-secondary);",
                        "Name"
                    }
                    input {
                        id: "edit-feed-title",
                        r#type: "text",
                        value: "{title_value}",
                        disabled: is_busy,
                        oninput: move |evt| {
                            title_value.set(evt.value());
                            if matches!(modal_state(), ModalState::Error(_)) {
                                modal_state.set(ModalState::Idle);
                            }
                        },
                        style: "padding:9px 12px; border:1px solid var(--border); border-radius:8px; background:var(--bg); color:var(--text-primary); font-size:14px; width:100%; box-sizing:border-box; opacity:{input_opacity};",
                    }
                }

                // ── Category picker ───────────────────────────
                div { style: "display:flex; flex-direction:column; gap:8px;",
                    label {
                        style: "font-size:12px; font-weight:500; color:var(--text-secondary);",
                        "Category"
                    }
                    match &*categories_future.read() {
                        None => rsx! {
                            span {
                                style: "font-size:12px; color:var(--text-muted);",
                                "Loading categories…"
                            }
                        },
                        Some(Err(e)) => rsx! {
                            span {
                                style: "font-size:12px; color:#ef4444;",
                                "Could not load categories: {e}"
                            }
                        },
                        Some(Ok(_)) => rsx! {
                            div { class: "cat-pills",
                                for cat in categories.iter() {
                                    {
                                        let cat_id = cat.id;
                                        let cat_name = cat.name.clone();
                                        let pill_class = if cat_choice() == CategoryChoice::Existing(cat_id) {
                                            "cat-pill active"
                                        } else {
                                            "cat-pill"
                                        };
                                        rsx! {
                                            button {
                                                key: "{cat_id}",
                                                class: "{pill_class}",
                                                disabled: is_busy,
                                                onclick: move |_| cat_choice.set(CategoryChoice::Existing(cat_id)),
                                                "{cat_name}"
                                            }
                                        }
                                    }
                                }
                                // "+ New category" pill
                                {
                                    let new_pill_class = if cat_choice() == CategoryChoice::New {
                                        "cat-pill new-pill active"
                                    } else {
                                        "cat-pill new-pill"
                                    };
                                    rsx! {
                                        button {
                                            class: "{new_pill_class}",
                                            disabled: is_busy,
                                            onclick: move |_| cat_choice.set(CategoryChoice::New),
                                            "New category"
                                        }
                                    }
                                }
                            }
                            // Inline name input — only when "New" is selected
                            if cat_choice() == CategoryChoice::New {
                                div { class: "new-cat-input",
                                    input {
                                        r#type: "text",
                                        placeholder: "Category name…",
                                        value: "{new_cat_name}",
                                        disabled: is_busy,
                                        oninput: move |evt| new_cat_name.set(evt.value()),
                                        autofocus: true,
                                    }
                                }
                            }
                        },
                    }
                }

                // ── Error banner ──────────────────────────────
                if let ModalState::Error(msg) = modal_state() {
                    div {
                        style: "display:flex; align-items:flex-start; gap:8px; padding:10px 14px; background:rgba(239,68,68,0.08); border:1px solid rgba(239,68,68,0.25); border-radius:8px;",
                        i {
                            class: "ph ph-warning-circle-fill",
                            style: "font-size:15px; color:#ef4444; flex-shrink:0; margin-top:1px;",
                        }
                        span {
                            style: "font-size:13px; color:#ef4444; line-height:1.4;",
                            "{msg}"
                        }
                    }
                }

                // ── Action buttons ────────────────────────────
                div { style: "display:flex; gap:10px; justify-content:space-between; align-items:center;",
                    // Delete button (left side)
                    button {
                        class: "modal-btn-delete",
                        disabled: is_busy,
                        onclick: handle_delete,
                        i { class: "ph ph-trash", style: "margin-right:5px;" }
                        "Delete"
                    }
                    // Cancel + Save (right side)
                    div { style: "display:flex; gap:10px;",
                        button {
                            class: "modal-btn-cancel",
                            disabled: is_busy,
                            onclick: move |_| on_close.call(()),
                            "Cancel"
                        }
                        button {
                            class: "modal-btn-add",
                            disabled: is_busy,
                            onclick: handle_save,
                            if matches!(modal_state(), ModalState::Saving) { "Saving…" } else { "Save" }
                        }
                    }
                }
            }
        }
    }
}
