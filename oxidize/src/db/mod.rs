//! Database access layer for Oxidize.
//!
//! This module owns the SQLite connection pool, runs schema migrations, and
//! exposes the full set of typed query functions through three sub-modules:
//!
//! - [`category`] — category CRUD
//! - [`feed`]     — feed subscription management
//! - [`article`]  — article upsert, read/starred state, queries
//!
//! # Usage
//!
//! ```rust,no_run
//! use crate::db::Db;
//!
//! async fn example() -> Result<(), crate::db::DbError> {
//!     let db = Db::open("oxidize.db").await?;
//!     crate::db::category::create(&db.pool, "Tech").await?;
//!     Ok(())
//! }
//! ```

pub mod article;
pub mod category;
pub mod feed;
pub mod settings;

use thiserror::Error;

// ── Error type ────────────────────────────────────────────────────────────────

/// All errors that can arise from database operations.
#[derive(Debug, Error)]
pub enum DbError {
    /// An underlying SQLx / SQLite error.
    #[error("Database error: {0}")]
    Sqlx(#[from] sqlx::Error),

    /// A migration failed.
    #[error("Migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),

    /// The requested row does not exist.
    #[error("Not found: {0}")]
    NotFound(String),

    /// A uniqueness constraint would be violated (e.g. duplicate name or URL).
    #[error("Conflict: {0}")]
    Conflict(String),

    /// A duplicate was detected at the application level (e.g. duplicate feed URL).
    #[error("Duplicate: {0}")]
    Duplicate(String),

    /// Caller-supplied data failed validation before reaching the database.
    #[error("Validation error: {0}")]
    Validation(String),
}

// ── Db handle ─────────────────────────────────────────────────────────────────

/// The application database handle.
///
/// Cheaply cloneable — all clones share the same underlying connection pool.
#[derive(Clone, Debug)]
pub struct Db {
    pub pool: sqlx::SqlitePool,
}

impl Db {
    /// Open (or create) an SQLite database at `path` and run any pending
    /// schema migrations.
    ///
    /// Pass `":memory:"` for an in-process ephemeral database (useful in
    /// tests).
    ///
    /// # Errors
    ///
    /// Returns [`DbError::Sqlx`] if the pool cannot be created, or
    /// [`DbError::Migrate`] if a migration fails.
    pub async fn open(path: &str) -> Result<Self, DbError> {
        use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
        use std::str::FromStr;

        let opts = SqliteConnectOptions::from_str(path)?
            .create_if_missing(true)
            // Enable WAL mode for better concurrent read performance.
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
            // Enforce foreign-key constraints at the connection level.
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            // A modest pool; SQLite write concurrency is bounded by the
            // single-writer model anyway.
            .max_connections(5)
            .connect_with(opts)
            .await?;

        let db = Self { pool };
        db.migrate().await?;
        Ok(db)
    }

    /// Run all pending migrations embedded in `server/migrations/`.
    async fn migrate(&self) -> Result<(), DbError> {
        sqlx::migrate!("./migrations").run(&self.pool).await?;
        log::info!("Database migrations applied successfully");
        Ok(())
    }
}
