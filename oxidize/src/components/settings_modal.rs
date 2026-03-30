#![allow(non_snake_case)]

use dioxus::prelude::*;

// ─────────────────────────────────────────────────────────────
// ReaderFont
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq, Copy)]
pub enum ReaderFont {
    CrimsonPro,
    Merriweather,
    Lora,
    LibreBaskerville,
    EbGaramond,
    OpenDyslexic,
    Nunito,
    AtkinsonHyperlegible,
}

impl ReaderFont {
    pub fn css_value(self) -> &'static str {
        match self {
            ReaderFont::CrimsonPro => "\"Crimson Pro\",serif",
            ReaderFont::Merriweather => "\"Merriweather\",serif",
            ReaderFont::Lora => "\"Lora\",serif",
            ReaderFont::LibreBaskerville => "\"Libre Baskerville\",serif",
            ReaderFont::EbGaramond => "\"EB Garamond\",serif",
            ReaderFont::OpenDyslexic => "\"OpenDyslexic\",system-ui,sans-serif",
            ReaderFont::Nunito => "\"Nunito\",system-ui,sans-serif",
            ReaderFont::AtkinsonHyperlegible => "\"Atkinson Hyperlegible\",system-ui,sans-serif",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ReaderFont::CrimsonPro => "Crimson Pro",
            ReaderFont::Merriweather => "Merriweather",
            ReaderFont::Lora => "Lora",
            ReaderFont::LibreBaskerville => "Libre Baskerville",
            ReaderFont::EbGaramond => "EB Garamond",
            ReaderFont::OpenDyslexic => "OpenDyslexic",
            ReaderFont::Nunito => "Nunito",
            ReaderFont::AtkinsonHyperlegible => "Atkinson Hyperlegible",
        }
    }

    pub fn preview_style(self) -> &'static str {
        match self {
            ReaderFont::CrimsonPro => "font-family:'Crimson Pro',serif",
            ReaderFont::Merriweather => "font-family:'Merriweather',serif",
            ReaderFont::Lora => "font-family:'Lora',serif",
            ReaderFont::LibreBaskerville => "font-family:'Libre Baskerville',serif",
            ReaderFont::EbGaramond => "font-family:'EB Garamond',serif",
            ReaderFont::OpenDyslexic => "font-family:'OpenDyslexic',sans-serif",
            ReaderFont::Nunito => "font-family:'Nunito',sans-serif",
            ReaderFont::AtkinsonHyperlegible => "font-family:'Atkinson Hyperlegible',sans-serif",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ReaderFont::CrimsonPro => "CrimsonPro",
            ReaderFont::Merriweather => "Merriweather",
            ReaderFont::Lora => "Lora",
            ReaderFont::LibreBaskerville => "LibreBaskerville",
            ReaderFont::EbGaramond => "EbGaramond",
            ReaderFont::OpenDyslexic => "OpenDyslexic",
            ReaderFont::Nunito => "Nunito",
            ReaderFont::AtkinsonHyperlegible => "AtkinsonHyperlegible",
        }
    }

    pub fn from_key(s: &str) -> Self {
        match s {
            "CrimsonPro" => ReaderFont::CrimsonPro,
            "Merriweather" => ReaderFont::Merriweather,
            "Lora" => ReaderFont::Lora,
            "LibreBaskerville" => ReaderFont::LibreBaskerville,
            "EbGaramond" => ReaderFont::EbGaramond,
            "OpenDyslexic" => ReaderFont::OpenDyslexic,
            "AtkinsonHyperlegible" => ReaderFont::AtkinsonHyperlegible,
            _ => ReaderFont::Nunito,
        }
    }
}

// ─────────────────────────────────────────────────────────────
// RetentionPolicy
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq, Copy)]
pub enum RetentionPolicy {
    Daily,
    Weekly,
    Monthly,
    Never,
}

impl RetentionPolicy {
    pub fn description(self) -> &'static str {
        match self {
            RetentionPolicy::Daily => "Keep read articles for 1 day",
            RetentionPolicy::Weekly => "Keep read articles for 1 week",
            RetentionPolicy::Monthly => "Keep read articles for 1 month",
            RetentionPolicy::Never => "Keep read articles forever",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            RetentionPolicy::Daily => "Daily",
            RetentionPolicy::Weekly => "Weekly",
            RetentionPolicy::Monthly => "Monthly",
            RetentionPolicy::Never => "Never",
        }
    }

    pub fn from_key(s: &str) -> Self {
        match s {
            "Daily" => RetentionPolicy::Daily,
            "Monthly" => RetentionPolicy::Monthly,
            "Never" => RetentionPolicy::Never,
            _ => RetentionPolicy::Weekly,
        }
    }
}

// ─────────────────────────────────────────────────────────────
// SettingsModal
// ─────────────────────────────────────────────────────────────

#[component]
pub fn SettingsModal(
    reader_font: ReaderFont,
    on_change_font: EventHandler<ReaderFont>,
    retention: Signal<RetentionPolicy>,
    title: Signal<String>,
    on_close: EventHandler<()>,
) -> Element {
    use_effect(move || {
        spawn(async {
            let _ = document::eval(
                "setTimeout(() => document.getElementById('settings-name')?.focus(), 0)",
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

    let current_retention = retention();
    let all_fonts = [
        ReaderFont::CrimsonPro,
        ReaderFont::Merriweather,
        ReaderFont::Lora,
        ReaderFont::LibreBaskerville,
        ReaderFont::EbGaramond,
        ReaderFont::OpenDyslexic,
        ReaderFont::Nunito,
        ReaderFont::AtkinsonHyperlegible,
    ];

    rsx! {
        div {
            style: "position:fixed; inset:0; background:rgba(0,0,0,0.55); display:flex; align-items:center; justify-content:center; z-index:1000; isolation:isolate;",
            onclick: move |_| on_close.call(()),
            onkeydown: move |evt| {
                if evt.key() == Key::Enter {
                    on_close.call(());
                }
            },

            div {
                style: "position:relative; z-index:1001; background:var(--surface); border:1px solid var(--border); border-radius:16px; width:480px; padding:32px; display:flex; flex-direction:column; gap:24px; box-shadow:0 24px 64px rgba(0,0,0,0.45);",
                onclick: move |evt| evt.stop_propagation(),

                // Name section
                div {
                    style: "display:flex; flex-direction:column; gap:14px;",

                    span {
                        style: "font-size:13px; font-weight:600; color:var(--text-primary);",
                        "Name"
                    }

                    input {
                        id: "settings-name",
                        r#type: "text",
                        class: "text-input",
                        value: "{title}",
                        oninput: move |evt| title.set(evt.value()),
                    }
                }

                // Font picker section
                div {
                    style: "display:flex; flex-direction:column; gap:14px;",

                    span {
                        style: "font-size:13px; font-weight:600; color:var(--text-primary);",
                        "Font"
                    }

                    // Font grid
                    div { class: "font-group",
                        for font in all_fonts {
                            {
                                let is_active = reader_font == font;
                                let label = font.label();
                                let preview_style = font.preview_style();
                                rsx! {
                                    button {
                                        key: "{label}",
                                        class: if is_active { "font-option active" } else { "font-option" },
                                        onclick: move |_| on_change_font.call(font),
                                        span { class: "font-preview", style: "{preview_style}", "Aa" }
                                        span { class: "font-label", "{label}" }
                                    }
                                }
                            }
                        }
                    }

                    // Live preview
                    div {
                        style: "margin-top:4px; padding:16px; border:1px solid var(--border); border-radius:10px; background:var(--bg);",
                        p {
                            style: "font-size:15px; line-height:1.7; color:var(--text-primary); font-family:{reader_font.css_value()}; margin:0;",
                            "The quick brown fox jumps over the lazy dog."
                        }
                    }
                }

                // Retention policy section
                div {
                    style: "display:flex; flex-direction:column; gap:14px;",

                    span {
                        style: "font-size:13px; font-weight:600; color:var(--text-primary);",
                        "Retention"
                    }

                    div {
                        style: "display:flex; gap:8px;",
                        button {
                            class: if current_retention == RetentionPolicy::Daily { "retention-btn active" } else { "retention-btn" },
                            onclick: move |_| retention.set(RetentionPolicy::Daily),
                            "1 day"
                        }
                        button {
                            class: if current_retention == RetentionPolicy::Weekly { "retention-btn active" } else { "retention-btn" },
                            onclick: move |_| retention.set(RetentionPolicy::Weekly),
                            "1 week"
                        }
                        button {
                            class: if current_retention == RetentionPolicy::Monthly { "retention-btn active" } else { "retention-btn" },
                            onclick: move |_| retention.set(RetentionPolicy::Monthly),
                            "1 month"
                        }
                        button {
                            class: if current_retention == RetentionPolicy::Never { "retention-btn active" } else { "retention-btn" },
                            onclick: move |_| retention.set(RetentionPolicy::Never),
                            "Never"
                        }
                    }

                    span {
                        style: "font-size:12px; color:var(--text-muted);",
                        "{current_retention.description()}"
                    }
                }

                // Done button
                div {
                    style: "display:flex; justify-content:flex-end;",
                    button {
                        class: "modal-btn-add",
                        onclick: move |_| on_close.call(()),
                        "Done"
                    }
                }
            }
        }
    }
}
