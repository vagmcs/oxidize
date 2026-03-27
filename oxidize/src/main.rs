#![allow(non_snake_case)]

mod components;
mod pages;
mod ui_api;
mod util;

// Server-only modules — excluded from the WASM build because their
// dependencies (tokio, sqlx, reqwest, etc.) do not compile for wasm32.
#[cfg(feature = "server")]
mod api;
#[cfg(feature = "server")]
mod db;
#[cfg(feature = "server")]
mod feed;

use pages::home::App;

// ── Entry point ───────────────────────────────────────────────────────────────
//
// Dioxus fullstack compiles this crate twice via `dx`:
//
//   1. Native target (feature = "server")
//      Runs as the HTTP server (axum under the hood).
//      Opens the SQLite database, runs migrations, injects the pool as an
//      Axum Extension, then serves via `dioxus::serve`.
//
//   2. WASM target (feature = "web")
//      Runs in the browser. Tokio and SQLx are not available.
//      LaunchBuilder::web() boots the Dioxus virtual DOM directly.
//
// `dx` sets exactly one of these two features on each compilation, so the
// cfg guards below are mutually exclusive at build time.

// ── Server-side entry point ───────────────────────────────────────────────────
//
// `dioxus::serve` is a plain synchronous function that creates exactly one
// Tokio runtime internally via `serve_router`. The async closure we pass runs
// inside that single runtime, so the SqlitePool is created in — and stays
// tied to — the correct runtime for its entire lifetime.
//
// The pool is injected into the Axum router as an Extension layer so that
// every #[server] function can extract it with
// `FullstackContext::extract::<Extension<SqlitePool>>()`.

#[cfg(feature = "server")]
fn main() {
    use std::env;

    // ── Logging ───────────────────────────────────────────────────────────────
    // Initialise our tracing subscriber before dioxus::serve so that ours
    // takes precedence. The env-filter honours RUST_LOG when set; "warn" is
    // the fallback. `tracing_subscriber` also bridges `log::*` macros via its
    // built-in log-compatibility layer, so existing log:: calls keep working.
    use tracing_subscriber::EnvFilter;
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")),
        )
        .init();

    // ── Database path ─────────────────────────────────────────────────────────
    let db_path = env::var("OXIDIZE_DB_PATH").unwrap_or_else(|_| "oxidize.db".to_string());

    // ── Launch ────────────────────────────────────────────────────────────────
    // `dioxus::serve` calls the closure every time the router needs to be
    // (re-)built (once on startup, again on each hot-reload patch). The closure
    // returns an Axum `Router` with our pool already attached.
    dioxus::serve(move || {
        let db_path = db_path.clone();
        async move {
            log::info!("Opening database at '{db_path}'");

            let pool = match db::Db::open(&db_path).await {
                Ok(db) => {
                    log::info!("Database ready");
                    db.pool
                }
                Err(e) => {
                    log::error!("Failed to open database: {e}");
                    return Err(anyhow::anyhow!("Failed to open database: {e}"));
                }
            };

            log::info!("Starting Oxidize server");

            use crate::feed::fetch::build_client;
            use dioxus::prelude::{DioxusRouterExt, ServeConfig};

            let client = build_client()
                .map_err(|e| anyhow::anyhow!("Failed to build HTTP client: {e}"))?;

            let router = axum::Router::new()
                .serve_dioxus_application(ServeConfig::new(), App)
                // Expose shared state as Axum Extensions so #[server] fns can
                // extract them with `Extension<T>`.
                .layer(axum::Extension(pool))
                .layer(axum::Extension(client));

            Ok(router)
        }
    });
}

// ── WASM / browser entry point ────────────────────────────────────────────────

#[cfg(feature = "web")]
fn main() {
    dioxus::LaunchBuilder::web().launch(App);
}

// ── Fallback (neither feature active — plain `cargo check` / `cargo test`) ───

#[cfg(not(any(feature = "server", feature = "web")))]
fn main() {
    // This branch is only reached when building with plain `cargo` (no dx).
    // `dioxus::launch` will panic at runtime if no renderer feature is active,
    // but that's fine — use `cargo test` for unit tests, `dx serve` to run.
    dioxus::launch(App);
}
