#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::mock::mock_categories;

// ─────────────────────────────────────────────────────────────
// CategoryChoice
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
pub enum CategoryChoice {
    Existing(u32),
    New,
}

// ─────────────────────────────────────────────────────────────
// AddFeedModal
// ─────────────────────────────────────────────────────────────

#[component]
pub fn AddFeedModal(on_close: EventHandler<()>) -> Element {
    let mut url_value: Signal<String> = use_signal(String::new);
    let categories = mock_categories();
    let first_cat_id = categories.first().map(|c| c.id).unwrap_or(1);
    let mut cat_choice: Signal<CategoryChoice> =
        use_signal(move || CategoryChoice::Existing(first_cat_id));
    let mut new_cat_name: Signal<String> = use_signal(String::new);

    rsx! {
        div {
            style: "position:fixed; inset:0; background:rgba(0,0,0,0.55); display:flex; align-items:center; justify-content:center; z-index:1000; isolation:isolate;",
            onclick: move |_| on_close.call(()),
            onkeydown: move |evt| {
                if evt.key() == Key::Escape {
                    on_close.call(());
                }
            },

            div {
                style: "position:relative; z-index:1001; background:var(--surface); border:1px solid var(--border); border-radius:16px; width:440px; padding:32px; display:flex; flex-direction:column; gap:20px; box-shadow:0 24px 64px rgba(0,0,0,0.45);",
                onclick: move |evt| evt.stop_propagation(),

                // Title
                span {
                    style: "font-size:17px; font-weight:600; color:var(--text-primary);",
                    "Add Feed"
                }

                // Feed URL field
                div { style: "display:flex; flex-direction:column; gap:6px;",
                    input {
                        id: "feed-url",
                        r#type: "url",
                        placeholder: "https://example.com/feed.xml",
                        value: "{url_value}",
                        oninput: move |evt| url_value.set(evt.value()),
                        style: "padding:9px 12px; border:1px solid var(--border); border-radius:8px; background:var(--bg); color:var(--text-primary); font-size:14px; width:100%;",
                    }
                }

                // Category picker
                div { style: "display:flex; flex-direction:column; gap:8px;",
                    label {
                        style: "font-size:12px; font-weight:500; color:var(--text-secondary);",
                        "Category"
                    }
                    div { class: "cat-pills",
                        // Existing category pills
                        for cat in categories.iter() {
                            {
                                let cat_id = cat.id;
                                let cat_name = cat.name;
                                rsx! {
                                    button {
                                        key: "{cat_id}",
                                        class: if cat_choice() == CategoryChoice::Existing(cat_id) { "cat-pill active" } else { "cat-pill" },
                                        onclick: move |_| cat_choice.set(CategoryChoice::Existing(cat_id)),
                                        "{cat_name}"
                                    }
                                }
                            }
                        }
                        // "New category…" pill
                        button {
                            class: if cat_choice() == CategoryChoice::New { "cat-pill new-pill active" } else { "cat-pill new-pill" },
                            onclick: move |_| cat_choice.set(CategoryChoice::New),
                            "+ New category"
                        }
                    }

                    // Inline input — only visible when "New" is selected
                    if cat_choice() == CategoryChoice::New {
                        div { class: "new-cat-input",
                            input {
                                r#type: "text",
                                placeholder: "Category name…",
                                value: "{new_cat_name}",
                                oninput: move |evt| new_cat_name.set(evt.value()),
                                autofocus: true,
                            }
                        }
                    }
                }

                // Action buttons
                div { style: "display:flex; gap:10px; justify-content:flex-end;",
                    button {
                        style: "padding:8px 18px; border:1px solid var(--border); background:transparent; color:var(--text-secondary); font-size:13px; font-weight:500; border-radius:8px; cursor:pointer;",
                        onclick: move |_| on_close.call(()),
                        "Cancel"
                    }
                    button {
                        style: "padding:8px 18px; border:none; background:var(--accent); color:#ffffff; font-size:13px; font-weight:600; border-radius:8px; cursor:pointer;",
                        onclick: move |_| on_close.call(()),
                        "Add"
                    }
                }
            }
        }
    }
}
