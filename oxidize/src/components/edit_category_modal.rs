#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::ui_api::{CategoryDto, delete_category, friendly_error, rename_category};

// ─────────────────────────────────────────────────────────────────────────────
// ModalState
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
enum ModalState {
    Idle,
    Saving,
    Error(String),
}

// ─────────────────────────────────────────────────────────────────────────────
// EditCategoryModal
// ─────────────────────────────────────────────────────────────────────────────

#[component]
pub fn EditCategoryModal(
    category: CategoryDto,
    on_close: EventHandler<()>,
    on_saved: EventHandler<()>,
    on_deleted: EventHandler<()>,
) -> Element {
    let cat_id = category.id;

    let mut name_value: Signal<String> = use_signal(|| category.name.clone());
    let mut modal_state: Signal<ModalState> = use_signal(|| ModalState::Idle);

    use_effect(move || {
        spawn(async {
            let _ = document::eval(
                "setTimeout(() => document.getElementById('edit-cat-name')?.focus(), 0)",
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

    let is_busy = matches!(modal_state(), ModalState::Saving);
    let input_opacity = if is_busy { "0.6" } else { "1" };

    // ── Save handler ──────────────────────────────────────────────────────────
    let mut do_save = move || {
        let name = name_value().trim().to_string();
        if name.is_empty() {
            modal_state.set(ModalState::Error("Name cannot be empty.".to_string()));
            return;
        }
        modal_state.set(ModalState::Saving);
        spawn(async move {
            match rename_category(cat_id, name).await {
                Ok(_) => on_saved.call(()),
                Err(e) => modal_state.set(ModalState::Error(friendly_error(&e))),
            }
        });
    };
    let handle_save = move |_| do_save();

    // ── Delete handler ────────────────────────────────────────────────────────
    let handle_delete = move |_| {
        spawn(async move {
            match delete_category(cat_id).await {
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
                style: "position:relative; z-index:1001; background:var(--surface); border:1px solid var(--border); border-radius:16px; width:400px; padding:32px; display:flex; flex-direction:column; gap:20px; box-shadow:0 24px 64px rgba(0,0,0,0.45);",
                onclick: move |evt| evt.stop_propagation(),

                // ── Name ──────────────────────────────────────────────────────
                div { style: "display:flex; flex-direction:column; gap:6px;",
                    label {
                        r#for: "edit-cat-name",
                        style: "font-size:12px; font-weight:500; color:var(--text-secondary);",
                        "Name"
                    }
                    input {
                        id: "edit-cat-name",
                        r#type: "text",
                        value: "{name_value}",
                        disabled: is_busy,
                        oninput: move |evt| {
                            name_value.set(evt.value());
                            if matches!(modal_state(), ModalState::Error(_)) {
                                modal_state.set(ModalState::Idle);
                            }
                        },
                        style: "padding:9px 12px; border:1px solid var(--border); border-radius:8px; background:var(--bg); color:var(--text-primary); font-size:14px; width:100%; box-sizing:border-box; opacity:{input_opacity};",
                    }
                }

                // ── Error banner ──────────────────────────────────────────────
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

                // ── Action buttons ────────────────────────────────────────────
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
