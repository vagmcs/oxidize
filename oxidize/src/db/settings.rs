//! Settings repository — get and upsert the single-row user preferences record.

use sqlx::SqlitePool;

use crate::db::DbError;

// ── Model ─────────────────────────────────────────────────────────────────────

pub struct Settings {
    pub font: String,
    pub retention: String,
    pub show_read: bool,
    /// `None` = follow OS; `Some("light")` / `Some("dark")` = explicit override.
    pub theme: Option<String>,
    pub title: String,
}

// ── Queries ───────────────────────────────────────────────────────────────────

/// Fetch the single settings row (id = 1).
pub async fn get(pool: &SqlitePool) -> Result<Settings, DbError> {
    let row: (String, String, i64, Option<String>, String) = sqlx::query_as(
        "SELECT font, retention, show_read, theme, title FROM settings WHERE id = 1",
    )
    .fetch_one(pool)
    .await?;

    Ok(Settings {
        font: row.0,
        retention: row.1,
        show_read: row.2 != 0,
        theme: row.3,
        title: row.4,
    })
}

/// Persist all settings fields, creating the singleton row if it doesn't exist.
pub async fn upsert(
    pool: &SqlitePool,
    font: &str,
    retention: &str,
    theme: Option<&str>,
    title: &str,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO settings (id, font, retention, theme, title)
         VALUES (1, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET
             font      = excluded.font,
             retention = excluded.retention,
             theme     = excluded.theme,
             title     = excluded.title",
    )
    .bind(font)
    .bind(retention)
    .bind(theme)
    .bind(title)
    .execute(pool)
    .await?;

    Ok(())
}
