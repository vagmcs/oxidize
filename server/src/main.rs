mod api;
mod db;
mod feed;

use std::env;

#[tokio::main]
async fn main() {
    // ── Logging ───────────────────────────────────────────────────────────────
    // Respect the RUST_LOG env var; fall back to "info" for our own crates and
    // "warn" for noisy dependencies.
    if env::var("RUST_LOG").is_err() {
        unsafe {
            env::set_var("RUST_LOG", "server=info,db=info,warn");
        }
    }
    env_logger::init();

    // ── Database ──────────────────────────────────────────────────────────────
    // The database path can be overridden via OXIDIZE_DB_PATH; default to a
    // file named "oxidize.db" in the current working directory.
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

    // ── Server ────────────────────────────────────────────────────────────────
    // TODO: launch the Dioxus fullstack server, passing `db` into the handler
    // context so that `api/` functions can access the pool.
    //
    // TODO: spawn the background feed-polling task (tokio::spawn), which will
    // call `api::feeds::poll_all_feeds(&db.pool)` on a configurable interval
    // (OXIDIZE_POLL_INTERVAL, default 15 minutes).

    log::info!("Oxidize server starting — press Ctrl+C to stop");

    // Placeholder: keep the process alive until Ctrl+C.
    // This will be replaced once the Dioxus server is wired up.
    tokio::signal::ctrl_c()
        .await
        .expect("failed to listen for Ctrl+C");

    log::info!("Shutting down");

    // Explicitly close the pool so all in-flight queries finish cleanly.
    db.pool.close().await;

    log::info!("Goodbye");
}
