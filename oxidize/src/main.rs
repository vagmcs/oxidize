#![allow(non_snake_case)]

mod components;
mod mock;
mod pages;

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
//      Opens the SQLite database, runs migrations, injects the pool into the
//      server context, then hands control to Dioxus via LaunchBuilder::server().
//
//   2. WASM target (feature = "web")
//      Runs in the browser. Tokio and SQLx are not available.
//      LaunchBuilder::web() boots the Dioxus virtual DOM directly.
//
// `dx` sets exactly one of these two features on each compilation, so the
// cfg guards below are mutually exclusive at build time.

// ── Server-side entry point ───────────────────────────────────────────────────

#[cfg(feature = "server")]
#[tokio::main]
async fn main() {
    use std::env;

    // ── Logging ───────────────────────────────────────────────────────────────
    // Respect RUST_LOG; fall back to info-level for our crate, warn for deps.
    if env::var("RUST_LOG").is_err() {
        // SAFETY: single-threaded before tokio spawns workers.
        unsafe {
            env::set_var("RUST_LOG", "oxidize=info,warn");
        }
    }
    env_logger::init();

    // ── Database ──────────────────────────────────────────────────────────────
    // OXIDIZE_DB_PATH overrides the default database file location.
    let db_path = env::var("OXIDIZE_DB_PATH").unwrap_or_else(|_| "oxidize.db".to_string());

    log::info!("Opening database at '{db_path}'");

    let db = match db::Db::open(&db_path).await {
        Ok(db) => {
            log::info!("Database ready");
            db
        }
        Err(e) => {
            log::error!("Failed to open database: {e}");
            std::process::exit(1);
        }
    };

    log::info!("Starting Oxidize server");

    // ── Launch ────────────────────────────────────────────────────────────────
    // LaunchBuilder::server() starts the axum HTTP server that:
    //   • Serves the compiled WASM bundle and static assets.
    //   • Handles #[server] function calls as JSON-over-HTTP POST requests.
    //   • Does server-side rendering for the initial page load.
    //
    // The database pool is injected into the server context so that every
    // #[server] handler can retrieve it with `server_context().extract::<...>()`.
    let pool = db.pool.clone();

    dioxus::LaunchBuilder::server()
        .with_context(pool)
        .launch(App);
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
