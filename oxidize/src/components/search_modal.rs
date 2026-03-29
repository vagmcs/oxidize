#![allow(non_snake_case)]

use dioxus::prelude::*;

/// Renders only the search input row. Query state and results are owned by the
/// parent so results can be rendered outside the overflow-hidden animation wrapper.
#[component]
pub fn SearchBar(
    query: Signal<String>,
    on_close: EventHandler<()>,
    selected_idx: Signal<Option<usize>>,
    results_count: usize,
    on_confirm: EventHandler<()>,
) -> Element {
    // Auto-focus when the bar becomes visible.
    use_effect(move || {
        spawn(async {
            let _ = document::eval(
                "setTimeout(() => document.getElementById('search-input')?.focus(), 0)",
            )
            .await;
        });
    });

    // Close on Escape via a document-level capture listener.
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

    rsx! {
        div { class: "reader-search-bar",
            div { class: "reader-search-bar-inner",
                i { class: "ph ph-magnifying-glass search-icon" }
                input {
                    id: "search-input",
                    class: "search-input",
                    r#type: "text",
                    placeholder: "Search articles…",
                    value: "{query}",
                    oninput: move |e| query.set(e.value()),
                    onkeydown: move |e| match e.key() {
                        Key::ArrowDown => {
                            if results_count > 0 {
                                selected_idx.set(Some(match selected_idx() {
                                    None => 0,
                                    Some(i) => (i + 1).min(results_count - 1),
                                }));
                            }
                        }
                        Key::ArrowUp => {
                            selected_idx.set(match selected_idx() {
                                None | Some(0) => None,
                                Some(i) => Some(i - 1),
                            });
                        }
                        Key::Enter => {
                            if selected_idx().is_some() {
                                on_confirm.call(());
                            }
                        }
                        _ => {}
                    },
                }
                if query().is_empty() {
                    span { class: "search-esc-hint", "esc" }
                } else {
                    button {
                        class: "search-clear-btn",
                        onclick: move |_| query.set(String::new()),
                        i { class: "ph ph-x" }
                    }
                }
            }
        }
    }
}
