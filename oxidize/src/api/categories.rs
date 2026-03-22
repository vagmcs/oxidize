//! Server-side API functions for category management.
//!
//! Each function in this module corresponds directly to a user-visible action
//! in the UI.  They validate their inputs, delegate to the [`crate::db::category`]
//! query functions, and return typed results that can be serialised and sent
//! to the frontend.
//!
//! Error handling follows a single convention: business-logic failures (not
//! found, duplicate name, validation) are surfaced as descriptive
//! [`ApiError`] values; unexpected database errors bubble up the same way
//! but carry the underlying message for logging.

use crate::api::ApiError;
use crate::db::category;

// ── Re-export the Category type for callers ───────────────────────────────────
pub use crate::db::category::Category;

// ── Category API ──────────────────────────────────────────────────────────────

/// Return every category, sorted alphabetically by name.
///
/// This is used to populate the sidebar and any category picker dropdowns.
pub async fn list_categories(pool: &sqlx::SqlitePool) -> Result<Vec<Category>, ApiError> {
    category::list(pool).await.map_err(|e| ApiError::from(e))
}

/// Create a new category with the given name.
///
/// # Errors
///
/// - [`ApiError::Validation`] — `name` is blank.
/// - [`ApiError::Conflict`]   — a category with that name already exists.
/// - [`ApiError::Database`]   — unexpected database error.
pub async fn create_category(pool: &sqlx::SqlitePool, name: &str) -> Result<Category, ApiError> {
    category::create(pool, name)
        .await
        .map_err(|e| ApiError::from(e))
}

/// Rename an existing category.
///
/// # Errors
///
/// - [`ApiError::Validation`] — `new_name` is blank.
/// - [`ApiError::NotFound`]   — no category with `id` exists.
/// - [`ApiError::Conflict`]   — `new_name` is already taken.
/// - [`ApiError::Database`]   — unexpected database error.
pub async fn rename_category(
    pool: &sqlx::SqlitePool,
    id: i64,
    new_name: &str,
) -> Result<Category, ApiError> {
    category::rename(pool, id, new_name)
        .await
        .map_err(|e| ApiError::from(e))
}

/// Delete a category by id.
///
/// The operation is refused when the category still has feeds assigned to it.
/// The caller must move or delete those feeds first.
///
/// # Errors
///
/// - [`ApiError::NotFound`]  — no category with `id` exists.
/// - [`ApiError::Conflict`]  — the category is not empty.
/// - [`ApiError::Database`]  — unexpected database error.
pub async fn delete_category(pool: &sqlx::SqlitePool, id: i64) -> Result<(), ApiError> {
    category::delete(pool, id)
        .await
        .map_err(|e| ApiError::from(e))
}
