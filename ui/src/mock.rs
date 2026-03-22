#![allow(non_snake_case)]

// ─────────────────────────────────────────────────────────────
// Data model
// ─────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
pub struct Category {
    pub id: u32,
    pub name: &'static str,
}

#[derive(Clone, PartialEq)]
pub struct Feed {
    pub id: u32,
    pub category_id: u32,
    pub title: &'static str,
    pub unread: u32,
}

#[derive(Clone, PartialEq)]
pub struct Article {
    pub id: u32,
    pub feed_id: u32,
    pub title: &'static str,
    pub feed_name: &'static str,
    pub age: &'static str,
    pub is_read: bool,
    pub is_starred: bool,
    pub author: &'static str,
    pub published: &'static str,
    pub body: &'static str,
}

// ─────────────────────────────────────────────────────────────
// Mock data
// ─────────────────────────────────────────────────────────────

pub fn mock_categories() -> Vec<Category> {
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

pub fn mock_feeds() -> Vec<Feed> {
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

pub fn mock_articles() -> Vec<Article> {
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
