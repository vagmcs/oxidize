#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::ui_api::{CategoryDto, add_feed, list_categories};

// ─────────────────────────────────────────────────────────────
// CategoryChoice
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
pub enum CategoryChoice {
    Existing(i64),
    New,
}

// ─────────────────────────────────────────────────────────────
// ModalState — tracks what the modal is doing right now
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
enum ModalState {
    /// Waiting for the user to fill in the form.
    Idle,
    /// A server call is in-flight.
    Loading,
    /// The server returned an error message.
    Error(String),
    /// Feed was added successfully.
    Success { title: String, article_count: usize },
}

// ─────────────────────────────────────────────────────────────
// AddFeedModal
// ─────────────────────────────────────────────────────────────

#[component]
pub fn AddFeedModal(on_close: EventHandler<()>, on_feed_added: EventHandler<()>) -> Element {
    // ── Form state ────────────────────────────────────────────
    let mut url_value: Signal<String> = use_signal(String::new);
    let mut title_value: Signal<String> = use_signal(String::new);
    let mut cat_choice: Signal<CategoryChoice> = use_signal(|| CategoryChoice::New);
    let mut new_cat_name: Signal<String> = use_signal(String::new);
    let mut modal_state: Signal<ModalState> = use_signal(|| ModalState::Idle);

    use_effect(move || {
        spawn(async {
            let _ = document::eval(
                "setTimeout(() => document.getElementById('feed-url')?.focus(), 0)",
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

    // ── Load categories from the server ───────────────────────
    let categories_future = use_resource(list_categories);

    // Auto-select the first existing category once on load.
    // A separate flag prevents this from re-firing on every render,
    // which would override the user clicking "+ New category".
    let mut initialized = use_signal(|| false);
    let categories: Vec<CategoryDto> = match &*categories_future.read() {
        Some(Ok(cats)) => {
            if !initialized() && !cats.is_empty() {
                initialized.set(true);
                cat_choice.set(CategoryChoice::Existing(cats[0].id));
            }
            cats.clone()
        }
        _ => vec![],
    };

    let is_loading = modal_state() == ModalState::Loading;

    // Pre-compute style values that depend on is_loading so we never put
    // bare `if` expressions inside RSX format strings (unsupported by the
    // dioxus RSX parser).
    let input_opacity = if is_loading { "0.6" } else { "1" };

    // ── Submit handler ────────────────────────────────────────
    let mut do_submit = move || {
        let url = url_value().trim().to_string();
        if url.is_empty() {
            modal_state.set(ModalState::Error("Please enter a feed URL.".to_string()));
            return;
        }

        let (category_id, new_cat) = match cat_choice() {
            CategoryChoice::Existing(id) => (Some(id), None),
            CategoryChoice::New => {
                let name = new_cat_name().trim().to_string();
                if name.is_empty() {
                    modal_state.set(ModalState::Error(
                        "Please enter a name for the new category.".to_string(),
                    ));
                    return;
                }
                (None, Some(name))
            }
        };

        modal_state.set(ModalState::Loading);

        let title = {
            let t = title_value().trim().to_string();
            if t.is_empty() { None } else { Some(t) }
        };

        spawn(async move {
            let result = add_feed(url, title, category_id, new_cat).await;
            match result {
                Ok(crate::ui_api::AddFeedResult::Added { feed, article_count }) => {
                    modal_state.set(ModalState::Success {
                        title: feed.title.clone(),
                        article_count,
                    });
                }
                Ok(crate::ui_api::AddFeedResult::AlreadySubscribed) => {
                    modal_state.set(ModalState::Error("Feed already exists.".to_string()));
                }
                Err(_) => {
                    modal_state.set(ModalState::Error("Invalid feed".to_string()));
                }
            }
        });
    };
    let handle_submit = move |_| do_submit();

    rsx! {
        div {
            style: "position:fixed; inset:0; background:rgba(0,0,0,0.55); display:flex; align-items:center; justify-content:center; z-index:1000; isolation:isolate;",
            onclick: move |_| {
                if !is_loading {
                    on_close.call(());
                }
            },
            onkeydown: move |evt| {
                if evt.key() == Key::Enter && !is_loading {
                    if matches!(modal_state(), ModalState::Success { .. }) {
                        on_feed_added.call(());
                    } else {
                        do_submit();
                    }
                }
            },

            div {
                style: "position:relative; z-index:1001; background:var(--surface); border:1px solid var(--border); border-radius:16px; width:440px; padding:32px; display:flex; flex-direction:column; gap:20px; box-shadow:0 24px 64px rgba(0,0,0,0.45);",
                onclick: move |evt| evt.stop_propagation(),

                // ── Success state ─────────────────────────────
                if let ModalState::Success { title, article_count } = modal_state() {
                    div {
                        style: "display:flex; flex-direction:column; gap:16px;",
                        div {
                            style: "display:flex; align-items:flex-start; gap:12px; padding:14px 16px; background:rgba(34,197,94,0.08); border:1px solid rgba(34,197,94,0.25); border-radius:10px;",
                            i {
                                class: "ph ph-check-circle-fill",
                                style: "font-size:18px; color:#22c55e; flex-shrink:0; margin-top:1px;",
                            }
                            div {
                                style: "display:flex; flex-direction:column; gap:2px;",
                                span {
                                    style: "font-size:14px; font-weight:600; color:var(--text-primary);",
                                    "\"{title}\" added!"
                                }
                                span {
                                    style: "font-size:12px; color:var(--text-secondary);",
                                    {
                                        let suffix = if article_count == 1 { "" } else { "s" };
                                        format!("{article_count} article{suffix} imported.")
                                    }
                                }
                            }
                        }
                        div {
                            style: "display:flex; justify-content:flex-end;",
                            button {
                                class: "modal-btn-save",
                                onclick: move |_| on_feed_added.call(()),
                                "Done"
                            }
                        }
                    }
                } else {
                    // ── Normal form ───────────────────────────

                    // Feed URL field (no label — placeholder is self-explanatory)
                    input {
                        id: "feed-url",
                        r#type: "url",
                        placeholder: "https://example.com/feed.xml",
                        value: "{url_value}",
                        disabled: is_loading,
                        oninput: move |evt| {
                            url_value.set(evt.value());
                            // Clear any previous error when the user starts typing.
                            if matches!(modal_state(), ModalState::Error(_)) {
                                modal_state.set(ModalState::Idle);
                            }
                        },
                        style: "padding:9px 12px; border:1px solid var(--border); border-radius:8px; background:var(--bg); color:var(--text-primary); font-size:14px; width:100%; box-sizing:border-box; opacity:{input_opacity};",
                    }

                    // Optional custom title
                    div { style: "display:flex; flex-direction:column; gap:6px;",
                        label {
                            r#for: "feed-title",
                            style: "font-size:12px; font-weight:500; color:var(--text-secondary);",
                            "Name (optional)"
                        }
                        input {
                            id: "feed-title",
                            r#type: "text",
                            placeholder: "Leave blank to use the feed's own title",
                            value: "{title_value}",
                            disabled: is_loading,
                            oninput: move |evt| title_value.set(evt.value()),
                            style: "padding:9px 12px; border:1px solid var(--border); border-radius:8px; background:var(--bg); color:var(--text-primary); font-size:14px; width:100%; box-sizing:border-box; opacity:{input_opacity};",
                        }
                    }

                    // Category picker
                    div { style: "display:flex; flex-direction:column; gap:8px;",
                        label {
                            style: "font-size:12px; font-weight:500; color:var(--text-secondary);",
                            "Category"
                        }

                        match &*categories_future.read() {
                            // Still loading categories
                            None => rsx! {
                                span {
                                    style: "font-size:12px; color:var(--text-muted);",
                                    "Loading categories…"
                                }
                            },
                            // Failed to load
                            Some(Err(e)) => rsx! {
                                span {
                                    style: "font-size:12px; color:#ef4444;",
                                    "Could not load categories: {e}"
                                }
                            },
                            // Loaded — show pills
                            Some(Ok(_)) => rsx! {
                                div { class: "cat-pills",
                                    // Existing category pills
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
                                                    disabled: is_loading,
                                                    onclick: move |_| cat_choice.set(CategoryChoice::Existing(cat_id)),
                                                    "{cat_name}"
                                                }
                                            }
                                        }
                                    }
                                    // "New category…" pill
                                    {
                                        let new_pill_class = if cat_choice() == CategoryChoice::New {
                                            "cat-pill new-pill active"
                                        } else {
                                            "cat-pill new-pill"
                                        };
                                        rsx! {
                                            button {
                                                class: "{new_pill_class}",
                                                disabled: is_loading,
                                                onclick: move |_| cat_choice.set(CategoryChoice::New),
                                                "New category"
                                            }
                                        }
                                    }
                                }

                                // Inline input — only visible when "New" is selected
                                if cat_choice() == CategoryChoice::New {
                                    div { class: "new-cat-input",
                                        input {
                                            r#type: "text",
                                            placeholder: "Category name…",
                                            value: "{new_cat_name}",
                                            disabled: is_loading,
                                            oninput: move |evt| new_cat_name.set(evt.value()),
                                            autofocus: true,
                                        }
                                    }
                                }
                            },
                        }
                    }

                    // Error banner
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

                    // Loading indicator
                    if is_loading {
                        div {
                            style: "display:flex; align-items:center; gap:8px; font-size:13px; color:var(--text-secondary);",
                            i { class: "ph ph-spinner", style: "font-size:15px; animation: spin 1s linear infinite;" }
                            "Fetching feed…"
                        }
                    }

                    // Action buttons
                    div { style: "display:flex; gap:10px; justify-content:flex-end;",
                        button {
                            class: "modal-btn-cancel",
                            disabled: is_loading,
                            onclick: move |_| on_close.call(()),
                            "Cancel"
                        }
                        button {
                            class: "modal-btn-add",
                            disabled: is_loading,
                            onclick: handle_submit,
                            if is_loading { "Adding…" } else { "Add Feed" }
                        }
                    }
                }
            }
        }
    }
}
