#![allow(non_snake_case)]

use dioxus::prelude::*;

// ─────────────────────────────────────────────────────────────
// Data model
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
struct Category {
    id: u32,
    name: &'static str,
}

#[derive(Clone, PartialEq)]
struct Feed {
    id: u32,
    category_id: u32,
    title: &'static str,
    unread: u32,
}

#[derive(Clone, PartialEq)]
struct Article {
    id: u32,
    feed_id: u32,
    title: &'static str,
    feed_name: &'static str,
    age: &'static str,
    is_read: bool,
    is_starred: bool,
    author: &'static str,
    published: &'static str,
    body: &'static str,
}

// ─────────────────────────────────────────────────────────────
// Mock data
// ─────────────────────────────────────────────────────────────

fn mock_categories() -> Vec<Category> {
    vec![
        Category {
            id: 1,
            name: "Tech",
        },
        Category {
            id: 2,
            name: "News",
        },
    ]
}

fn mock_feeds() -> Vec<Feed> {
    vec![
        Feed {
            id: 1,
            category_id: 1,
            title: "Hacker News",
            unread: 5,
        },
        Feed {
            id: 2,
            category_id: 1,
            title: "Lobsters",
            unread: 2,
        },
        Feed {
            id: 3,
            category_id: 2,
            title: "Reuters",
            unread: 3,
        },
        Feed {
            id: 4,
            category_id: 2,
            title: "BBC",
            unread: 0,
        },
    ]
}

fn mock_articles() -> Vec<Article> {
    vec![
        Article {
            id: 1,
            feed_id: 1,
            title: "Rust 2025 Edition Announced",
            feed_name: "Hacker News",
            age: "2h ago",
            is_read: false,
            is_starred: true,
            author: "Alice Smith",
            published: "Jan 12, 2025",
            body: "<p>The Rust project has officially announced the Rust 2025 Edition, bringing a \
                   host of ergonomic improvements and long-awaited language features. The edition \
                   stabilises <code>let-else</code> chaining, improves the borrow checker with \
                   Polonius, and introduces a revised module system that reduces boilerplate for \
                   the common case.</p>\
                   <p>Edition migrations will be fully automated via <code>cargo fix --edition</code>, \
                   following the tradition set by the 2018 and 2021 editions. The tooling team has \
                   worked hard to ensure that no code is left behind, with a compatibility lint that \
                   runs on stable Rust six months before the edition ships.</p>\
                   <p>Community reaction has been enthusiastic. Many developers cite the improved async \
                   ergonomics — particularly the stabilisation of async closures and async drop — as the \
                   single most impactful change. The release is scheduled for the second half of 2025, \
                   coinciding with Rust's tenth anniversary as a stable language.</p>",
        },
        Article {
            id: 2,
            feed_id: 1,
            title: "The Case for Borrow Checking in Systems Code",
            feed_name: "Hacker News",
            age: "5h ago",
            is_read: false,
            is_starred: false,
            author: "Bob Chen",
            published: "Jan 12, 2025",
            body: "<p>A detailed post-mortem of a production memory-safety incident at a large \
                   infrastructure company has reignited the debate around borrow checking as a \
                   first-class language feature. The incident, caused by a use-after-free in a \
                   custom allocator, went undetected for eleven months before manifesting as data \
                   corruption in a live system.</p>\
                   <p>The author argues that Rust's borrow checker would have caught the bug at \
                   compile time, and presents a side-by-side comparison of the original C++ code \
                   and an equivalent Rust implementation. The Rust version is slightly more verbose \
                   but, crucially, the error is structurally impossible to express.</p>\
                   <p>Critics in the comments point out that formal verification and fuzz testing \
                   could have also caught the issue, and that the ergonomic cost of borrow checking \
                   is non-trivial for teams coming from garbage-collected languages. The discussion \
                   remains lively with over 400 comments.</p>",
        },
        Article {
            id: 3,
            feed_id: 1,
            title: "WebAssembly Reaches 2.0 Specification",
            feed_name: "Hacker News",
            age: "1d ago",
            is_read: true,
            is_starred: false,
            author: "Carol Davies",
            published: "Jan 11, 2025",
            body: "<p>The W3C WebAssembly Working Group has published the final WebAssembly 2.0 \
                   specification after two years of work. The new specification formalises several \
                   features that had been available in browsers for some time, including bulk memory \
                   operations, reference types, SIMD instructions, and multiple return values from \
                   functions.</p>\
                   <p>Beyond formalisation, WebAssembly 2.0 introduces component model foundations — \
                   a typed interface format that allows Wasm modules to interoperate regardless of \
                   the language they were compiled from. This is considered a pivotal step toward a \
                   true polyglot ecosystem on both the web and edge computing platforms.</p>\
                   <p>Major browser vendors have committed to full 2.0 support within the next two \
                   stable releases. The Bytecode Alliance has already updated its toolchain suite — \
                   including <code>wasm-tools</code>, <code>wit-bindgen</code>, and \
                   <code>wasmtime</code> — to target the new specification.</p>",
        },
        Article {
            id: 4,
            feed_id: 2,
            title: "Ask Lobsters: What's your build system?",
            feed_name: "Lobsters",
            age: "3h ago",
            is_read: false,
            is_starred: false,
            author: "Dan Kowalski",
            published: "Jan 12, 2025",
            body: "<p>A popular thread on Lobsters asks the community which build systems they use \
                   in production. The answers are a fascinating snapshot of the diversity in systems \
                   programming. Cargo dominates for Rust projects, with many respondents praising \
                   its integrated dependency management. Bazel and Buck2 appear frequently for large \
                   monorepos, with several engineers from big tech companies describing multi-language \
                   builds that compile millions of lines of code in under a minute thanks to \
                   aggressive remote caching.</p>\
                   <p>Nix and Guix make a strong showing among the functional programming crowd, with \
                   advocates arguing that reproducible builds are non-negotiable for any serious \
                   deployment pipeline. Meanwhile, a surprising number of respondents still rely on \
                   plain Makefiles, citing simplicity and portability as their primary virtues.</p>\
                   <p>The most upvoted comment simply reads: the best build system is the one your \
                   team already knows. The thread has sparked a lively sub-discussion about whether \
                   build-system diversity is a sign of a healthy ecosystem or a symptom of collective \
                   indecision.</p>",
        },
        Article {
            id: 5,
            feed_id: 3,
            title: "Global Markets Rally on Fed Pause",
            feed_name: "Reuters",
            age: "1h ago",
            is_read: false,
            is_starred: false,
            author: "Emma Rossi",
            published: "Jan 12, 2025",
            body: "<p>Global equity markets surged on Monday after the U.S. Federal Reserve \
                   signalled it would hold interest rates steady at its next meeting, easing fears \
                   of further monetary tightening. The S&amp;P 500 closed up 1.8%, its strongest \
                   single-day gain since October, while the Nasdaq Composite rose 2.3% on renewed \
                   appetite for growth stocks.</p>\
                   <p>European markets followed suit, with the FTSE 100 adding 1.2% and the DAX \
                   climbing 1.5%. Asian markets, which had already closed before the Fed statement, \
                   are expected to open higher on Tuesday. Bond yields fell sharply, with the 10-year \
                   U.S. Treasury yield dropping 12 basis points to 4.31%.</p>\
                   <p>Analysts cautioned that the rally may be premature. The Fed has paused before \
                   and then resumed hiking, noted one fixed-income strategist. Markets are pricing \
                   in cuts that may not materialise if core inflation remains sticky. The next CPI \
                   reading, due Thursday, will be closely watched.</p>",
        },
        Article {
            id: 6,
            feed_id: 3,
            title: "Climate Summit Reaches New Agreement",
            feed_name: "Reuters",
            age: "6h ago",
            is_read: true,
            is_starred: true,
            author: "Fiona Nakamura",
            published: "Jan 12, 2025",
            body: "<p>Delegates from 194 countries concluded the Geneva Climate Summit with a \
                   landmark agreement to accelerate the phaseout of unabated coal power by 2035 in \
                   developed nations and 2045 globally. The deal, brokered after 72 hours of \
                   intensive negotiations, goes further than the commitments made at previous \
                   summits and has been described by the UN Secretary-General as the most \
                   consequential climate agreement since Paris.</p>\
                   <p>The agreement includes a new Loss and Damage Fund with an initial \
                   capitalisation of $400 billion, to be distributed to the most vulnerable nations \
                   over the next decade. Crucially, the fund's governance structure gives recipient \
                   countries a majority vote on disbursements — a concession that developing nations \
                   had demanded since the fund was first proposed.</p>\
                   <p>Environmental groups gave the deal a cautious welcome, noting that \
                   implementation will depend entirely on domestic legislation in signatory \
                   countries. Agreements are words on paper until parliaments act, said one \
                   prominent campaigner. The hard work starts now.</p>",
        },
    ]
}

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
enum Selection {
    All,
    Starred,
    Category(u32),
    Feed(u32),
}

// ─────────────────────────────────────────────────────────────
// Reader font choice
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq, Copy)]
enum ReaderFont {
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
    fn css_value(self) -> &'static str {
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

    fn label(self) -> &'static str {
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

    fn preview_style(self) -> &'static str {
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
}

// ─────────────────────────────────────────────────────────────
// main
// ─────────────────────────────────────────────────────────────

fn main() {
    dioxus::launch(App);
}

// ─────────────────────────────────────────────────────────────
// App
// ─────────────────────────────────────────────────────────────

#[component]
fn App() -> Element {
    let mut selection: Signal<Selection> = use_signal(|| Selection::Starred);
    let mut selected_article_id: Signal<Option<u32>> = use_signal(|| None);
    let mut show_add_feed_modal: Signal<bool> = use_signal(|| false);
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
    let mut reader_font: Signal<ReaderFont> = use_signal(|| ReaderFont::CrimsonPro);

    // Resizable column widths (px)
    let mut sidebar_width: Signal<f64> = use_signal(|| 240.0);
    let mut list_width: Signal<f64> = use_signal(|| 340.0);

    // Drag state: which handle is active + last mouse X
    let mut dragging: Signal<Option<&'static str>> = use_signal(|| None); // "sidebar" | "list"
    let mut drag_start_x: Signal<f64> = use_signal(|| 0.0);
    let mut drag_start_w: Signal<f64> = use_signal(|| 0.0);

    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/style.css") }
        document::Script { src: "https://unpkg.com/@phosphor-icons/web@2.1.1/src/index.js" }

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
                selection: selection(),
                selected_article_id: selected_article_id(),
                on_select_article: move |id: u32| selected_article_id.set(Some(id)),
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
                selected_article_id: selected_article_id(),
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
            }
        }
        if show_settings_modal() {
            SettingsModal {
                reader_font: reader_font(),
                on_change_font: move |f: ReaderFont| reader_font.set(f),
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

// ─────────────────────────────────────────────────────────────
// Sidebar
// ─────────────────────────────────────────────────────────────

#[component]
fn Sidebar(
    width: f64,
    selection: Selection,
    is_dark: bool,
    on_select: EventHandler<Selection>,
    on_add_feed: EventHandler<()>,
    on_toggle_theme: EventHandler<()>,
    on_open_settings: EventHandler<()>,
) -> Element {
    let categories = mock_categories();
    let feeds = mock_feeds();
    let is_starred_active = selection == Selection::Starred;
    let collapsed: Signal<Vec<u32>> = use_signal(Vec::new);
    let theme_icon_class = if is_dark { "ph ph-sun" } else { "ph ph-moon" };
    let theme_title = if is_dark {
        "Switch to light mode"
    } else {
        "Switch to dark mode"
    };

    rsx! {
        div {
            style: "width:{width}px; min-width:{width}px; height:100vh; overflow-y:auto; background:var(--surface); display:flex; flex-direction:column;",

            // App title row + theme toggle
            div {
                style: "padding:20px 16px 12px; display:flex; align-items:center; justify-content:space-between;",
                span {
                    style: "font-size:16px; font-weight:600; color:var(--accent); letter-spacing:-0.3px;",
                    "Oxidize"
                }
                div {
                    style: "display:flex; align-items:center; gap:4px;",
                    button {
                        title: "{theme_title}",
                        style: "background:transparent; border:none; cursor:pointer; font-size:15px; color:var(--text-muted); padding:2px 4px; line-height:1;",
                        onclick: move |_| on_toggle_theme.call(()),
                        i { class: "{theme_icon_class}" }
                    }
                    button {
                        title: "Settings",
                        style: "background:transparent; border:none; cursor:pointer; font-size:15px; color:var(--text-muted); padding:2px 4px; line-height:1;",
                        onclick: move |_| on_open_settings.call(()),
                        i { class: "ph ph-gear" }
                    }
                }
            }
            div { style: "height:1px; background:var(--border); margin:0 16px;" }

            div { style: "padding:8px 0; flex:1;",

                // Starred
                div {
                    class: "nav-row",
                    style: "display:flex; align-items:center; gap:6px; padding:7px 16px; cursor:pointer; border-radius:6px; margin:0 6px; background:{nav_bg(is_starred_active)};",
                    onclick: move |_| on_select.call(Selection::Starred),
                    i { class: "ph ph-push-pin", style: "font-size:14px; color:{nav_color(is_starred_active)};" }
                    span { style: "font-size:13px; font-weight:500; color:{nav_color(is_starred_active)};", "Pinned" }
                }

                div { style: "height:1px; background:var(--border); margin:8px 16px;" }

                // Categories
                for cat in categories.iter() {
                    SidebarCategory {
                        key: "{cat.id}",
                        cat_id: cat.id,
                        cat_name: cat.name,
                        feeds: feeds.clone(),
                        selection: selection.clone(),
                        collapsed,
                        on_select,
                    }
                }
            }

            // Add Feed button
            div { style: "padding:16px;",
                button {
                    class: "btn-add-feed",
                    onclick: move |_| on_add_feed.call(()),
                    "Add Feed"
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
    cat_id: u32,
    cat_name: &'static str,
    feeds: Vec<Feed>,
    selection: Selection,
    collapsed: Signal<Vec<u32>>,
    on_select: EventHandler<Selection>,
) -> Element {
    let cat_feeds: Vec<Feed> = feeds
        .into_iter()
        .filter(|f| f.category_id == cat_id)
        .collect();

    let is_collapsed = collapsed.read().contains(&cat_id);
    let arrow_class = if is_collapsed {
        "ph ph-caret-right"
    } else {
        "ph ph-caret-down"
    };
    let is_cat_active = selection == Selection::Category(cat_id);

    rsx! {
        // Category header — clicking selects the whole category
        div {
            class: "nav-row",
            style: "display:flex; align-items:center; justify-content:space-between; padding:6px 16px; cursor:pointer; user-select:none; border-radius:6px; margin:0 6px; background:{nav_bg(is_cat_active)};",
            onclick: move |_| on_select.call(Selection::Category(cat_id)),

            div {
                style: "display:flex; align-items:center; gap:6px;",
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
                    style: "font-size:11px; font-weight:600; letter-spacing:0.06em; text-transform:uppercase; color:{nav_color(is_cat_active)};",
                    "{cat_name}"
                }
            }


        }

        // Feed rows (only when not collapsed)
        if !is_collapsed {
            for feed in cat_feeds.iter() {
                SidebarFeedRow {
                    key: "{feed.id}",
                    feed: feed.clone(),
                    selection: selection.clone(),
                    on_select,
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// SidebarFeedRow
// ─────────────────────────────────────────────────────────────

#[component]
fn SidebarFeedRow(feed: Feed, selection: Selection, on_select: EventHandler<Selection>) -> Element {
    let feed_id = feed.id;
    let is_active = selection == Selection::Feed(feed_id);

    rsx! {
        div {
            class: "nav-row",
            style: "display:flex; align-items:center; justify-content:space-between; padding:6px 16px 6px 32px; cursor:pointer; border-radius:6px; margin:0 6px; background:{nav_bg(is_active)};",
            onclick: move |_| on_select.call(Selection::Feed(feed_id)),
            span {
                style: "font-size:13px; color:{nav_color(is_active)}; white-space:nowrap; overflow:hidden; text-overflow:ellipsis;",
                "{feed.title}"
            }
            if feed.unread > 0 {
                UnreadBadge { count: feed.unread, active: is_active }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// UnreadBadge
// ─────────────────────────────────────────────────────────────

#[component]
fn UnreadBadge(count: u32, active: bool) -> Element {
    let bg = if active {
        "var(--accent)"
    } else {
        "rgba(217,119,6,0.15)"
    };
    let color = if active { "#ffffff" } else { "var(--accent)" };

    rsx! {
        span {
            style: "font-size:10px; font-weight:600; padding:1px 6px; border-radius:10px; background:{bg}; color:{color}; min-width:18px; text-align:center; flex-shrink:0;",
            "{count}"
        }
    }
}

// ─────────────────────────────────────────────────────────────
// ArticleList
// ─────────────────────────────────────────────────────────────

#[component]
fn ArticleList(
    width: f64,
    selection: Selection,
    selected_article_id: Option<u32>,
    on_select_article: EventHandler<u32>,
) -> Element {
    let articles = mock_articles();
    let feeds = mock_feeds();
    let categories = mock_categories();

    // Filter articles according to the current selection
    let visible: Vec<Article> = articles
        .into_iter()
        .filter(|a| match &selection {
            Selection::All => true,
            Selection::Starred => a.is_starred,
            Selection::Category(cat_id) => feeds
                .iter()
                .find(|f| f.id == a.feed_id)
                .map(|f| f.category_id == *cat_id)
                .unwrap_or(false),
            Selection::Feed(feed_id) => a.feed_id == *feed_id,
        })
        .collect();

    // Derive a human-readable header title
    let header_title: &str = match &selection {
        Selection::All => "All Feeds",
        Selection::Starred => "Pinned",
        Selection::Category(cat_id) => categories
            .iter()
            .find(|c| c.id == *cat_id)
            .map(|c| c.name)
            .unwrap_or("Category"),
        Selection::Feed(feed_id) => feeds
            .iter()
            .find(|f| f.id == *feed_id)
            .map(|f| f.title)
            .unwrap_or("Feed"),
    };

    rsx! {
        div {
            style: "width:{width}px; min-width:{width}px; height:100vh; overflow-y:auto; background:var(--bg); display:flex; flex-direction:column;",

            // Sticky header
            div {
                style: "padding:16px 16px 12px; position:sticky; top:0; background:var(--bg); z-index:1; border-bottom:1px solid var(--border);",
                span {
                    style: "font-size:11px; font-weight:600; letter-spacing:0.08em; text-transform:uppercase; color:var(--text-muted);",
                    "{header_title}"
                }
            }

            div { style: "flex:1;",
                if visible.is_empty() {
                    div {
                        style: "padding:48px 16px; text-align:center; color:var(--text-muted); font-size:13px;",
                        "No articles"
                    }
                }

                for (i, article) in visible.iter().enumerate() {
                    ArticleCard {
                        key: "{article.id}",
                        article: article.clone(),
                        is_active: selected_article_id == Some(article.id),
                        show_divider: i < visible.len() - 1,
                        on_select: move |id: u32| on_select_article.call(id),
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
    article: Article,
    is_active: bool,
    show_divider: bool,
    on_select: EventHandler<u32>,
) -> Element {
    let article_id = article.id;
    let card_bg = if is_active {
        "rgba(217,119,6,0.08)"
    } else {
        "transparent"
    };
    let dot_bg = if !article.is_read {
        "var(--accent)"
    } else {
        "transparent"
    };
    let title_weight = if !article.is_read { "600" } else { "400" };

    rsx! {
        div {
            style: "position:relative; cursor:pointer;",
            onclick: move |_| on_select.call(article_id),

            div {
                class: "article-card-inner",
                style: "display:flex; align-items:flex-start; padding:12px 16px; background:{card_bg}; gap:10px;",

                // Unread dot
                div {
                    style: "margin-top:6px; width:6px; min-width:6px; height:6px; border-radius:50%; background:{dot_bg}; flex-shrink:0;",
                }

                div { style: "flex:1; min-width:0;",
                    div {
                        class: "article-title",
                        style: "font-size:13px; font-weight:{title_weight}; color:var(--text-primary); line-height:1.4; margin-bottom:4px;",
                        title: "{article.title}",
                        "{article.title}"
                    }
                    div {
                        style: "display:flex; align-items:center; justify-content:space-between; gap:8px;",
                        span {
                            style: "font-size:11px; color:var(--text-muted); white-space:nowrap; overflow:hidden; text-overflow:ellipsis;",
                            "{article.feed_name} · {article.age}"
                        }
                        if article.is_starred {
                            i { class: "ph ph-push-pin-fill", style: "font-size:13px; color:var(--accent); flex-shrink:0;" }
                        }
                    }
                }
            }

            if show_divider {
                div { style: "height:1px; background:var(--border); margin:0 16px;" }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// ReaderPane
// ─────────────────────────────────────────────────────────────

#[component]
fn ReaderPane(selected_article_id: Option<u32>, reader_font: ReaderFont) -> Element {
    let articles = mock_articles();
    let article = selected_article_id.and_then(|id| articles.into_iter().find(|a| a.id == id));

    rsx! {
        div {
            style: "flex:1; height:100vh; overflow-y:auto; background:var(--bg);",

            if let Some(a) = article {
                ReaderContent { article: a, reader_font }
            } else {
                ReaderEmpty {}
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// ReaderEmpty
// ─────────────────────────────────────────────────────────────

#[component]
fn ReaderEmpty() -> Element {
    rsx! {
        div {
            style: "display:flex; flex-direction:column; align-items:center; justify-content:center; height:100%; gap:16px;",
            span {
                style: "font-size:72px; font-weight:800; color:var(--border); letter-spacing:-4px; line-height:1; user-select:none;",
                "O"
            }
            span {
                style: "font-size:14px; color:var(--text-muted);",
                "Select an article to read"
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// ReaderContent
// ─────────────────────────────────────────────────────────────

#[component]
fn ReaderContent(article: Article, reader_font: ReaderFont) -> Element {
    let pin_icon_class = if article.is_starred {
        "ph ph-push-pin-fill"
    } else {
        "ph ph-push-pin"
    };
    let star_color = if article.is_starred {
        "var(--accent)"
    } else {
        "var(--text-muted)"
    };
    let star_title = if article.is_starred {
        "Unpin article"
    } else {
        "Pin article"
    };
    let body = article.body;

    rsx! {
        div {
            style: "padding:48px 32px; max-width:calc(72ch + 64px); margin:0 auto;",

            // Feed · author · date
            div {
                style: "font-size:11px; font-weight:600; letter-spacing:0.07em; text-transform:uppercase; color:var(--text-muted); margin-bottom:12px;",
                "{article.feed_name}  ·  {article.author}  ·  {article.published}"
            }

            // Title + star
            div {
                style: "display:flex; align-items:flex-start; gap:12px; margin-bottom:20px;",
                h1 {
                    style: "font-size:28px; font-weight:600; line-height:1.3; color:var(--text-primary); flex:1; font-family:{reader_font.css_value()};",
                    "{article.title}"
                }
                span {
                    style: "font-size:22px; color:{star_color}; cursor:pointer; flex-shrink:0; margin-top:4px; user-select:none;",
                    title: "{star_title}",
                    i { class: "{pin_icon_class}", style: "font-size:22px;" }
                }
            }

            // Divider
            hr { style: "border:none; border-top:1px solid var(--border); margin-bottom:28px;" }

            // Prose body
            div {
                class: "prose",
                dangerous_inner_html: "{body}",
            }

            // Footer
            div {
                style: "margin-top:40px; padding-top:24px; border-top:1px solid var(--border);",
                a {
                    href: "#",
                    style: "font-size:13px; font-weight:500; color:var(--accent); text-decoration:none;",
                    "Open original →"
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// AddFeedModal
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
enum CategoryChoice {
    Existing(u32),
    New,
}

#[component]
fn AddFeedModal(on_close: EventHandler<()>) -> Element {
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

// ─────────────────────────────────────────────────────────────
// SettingsModal
// ─────────────────────────────────────────────────────────────

#[component]
fn SettingsModal(
    reader_font: ReaderFont,
    on_change_font: EventHandler<ReaderFont>,
    on_close: EventHandler<()>,
) -> Element {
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
                if evt.key() == Key::Escape {
                    on_close.call(());
                }
            },

            div {
                style: "position:relative; z-index:1001; background:var(--surface); border:1px solid var(--border); border-radius:16px; width:480px; padding:32px; display:flex; flex-direction:column; gap:24px; box-shadow:0 24px 64px rgba(0,0,0,0.45);",
                onclick: move |evt| evt.stop_propagation(),

                // Header
                div {
                    style: "display:flex; align-items:center; justify-content:space-between;",
                    span {
                        style: "font-size:17px; font-weight:600; color:var(--text-primary);",
                        "Settings"
                    }
                    button {
                        style: "background:transparent; border:none; cursor:pointer; font-size:18px; color:var(--text-muted); padding:2px 4px; line-height:1;",
                        onclick: move |_| on_close.call(()),
                        i { class: "ph ph-x" }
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

                // Done button
                div {
                    style: "display:flex; justify-content:flex-end;",
                    button {
                        style: "padding:8px 20px; border:none; background:var(--accent); color:#ffffff; font-size:13px; font-weight:600; border-radius:8px; cursor:pointer;",
                        onclick: move |_| on_close.call(()),
                        "Done"
                    }
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────
// Style helpers
// ─────────────────────────────────────────────────────────────

fn nav_bg(active: bool) -> &'static str {
    if active {
        "rgba(217,119,6,0.08)"
    } else {
        "transparent"
    }
}

fn nav_color(active: bool) -> &'static str {
    if active {
        "var(--accent)"
    } else {
        "var(--text-primary)"
    }
}
