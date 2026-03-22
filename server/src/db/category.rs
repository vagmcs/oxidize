//! Category repository — CRUD operations for feed categories.

use sqlx::SqlitePool;

use crate::db::DbError;

// ── Row type ──────────────────────────────────────────────────────────────────

/// A named group that organises feeds.
#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub id: i64,
    /// Unique, non-empty. The sidebar always orders categories alphabetically.
    pub name: String,
}

// ── Queries ───────────────────────────────────────────────────────────────────

/// Return every category, sorted alphabetically by name.
pub async fn list(pool: &SqlitePool) -> Result<Vec<Category>, DbError> {
    let rows = sqlx::query("SELECT id, name FROM categories ORDER BY name ASC")
        .fetch_all(pool)
        .await?;

    rows.iter()
        .map(|r| {
            use sqlx::Row;
            Ok(Category {
                id: r.try_get("id")?,
                name: r.try_get("name")?,
            })
        })
        .collect()
}

/// Return a single category by its primary key, or `None` if not found.
pub async fn get(pool: &SqlitePool, id: i64) -> Result<Option<Category>, DbError> {
    let row = sqlx::query("SELECT id, name FROM categories WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;

    row.map(|r| {
        use sqlx::Row;
        Ok(Category {
            id: r.try_get("id")?,
            name: r.try_get("name")?,
        })
    })
    .transpose()
}

/// Insert a new category and return it (with the auto-assigned id).
///
/// # Errors
///
/// - [`DbError::Validation`] when `name` is empty.
/// - [`DbError::Conflict`]   when a category with that name already exists.
/// - [`DbError::Sqlx`]       for any other database error.
pub async fn create(pool: &SqlitePool, name: &str) -> Result<Category, DbError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(DbError::Validation(
            "Category name must not be empty".to_string(),
        ));
    }

    let id = sqlx::query("INSERT INTO categories (name) VALUES (?)")
        .bind(name)
        .execute(pool)
        .await
        .map_err(|e| map_unique_violation(e, format!("A category named '{name}' already exists")))?
        .last_insert_rowid();

    Ok(Category {
        id,
        name: name.to_string(),
    })
}

/// Rename an existing category and return the updated row.
///
/// # Errors
///
/// - [`DbError::Validation`] when `new_name` is empty.
/// - [`DbError::NotFound`]   when no category with `id` exists.
/// - [`DbError::Conflict`]   when `new_name` is already taken by another category.
/// - [`DbError::Sqlx`]       for any other database error.
pub async fn rename(pool: &SqlitePool, id: i64, new_name: &str) -> Result<Category, DbError> {
    let new_name = new_name.trim();
    if new_name.is_empty() {
        return Err(DbError::Validation(
            "Category name must not be empty".to_string(),
        ));
    }

    // Verify the category exists before attempting the update.
    get(pool, id)
        .await?
        .ok_or_else(|| DbError::NotFound(format!("Category {id} not found")))?;

    sqlx::query("UPDATE categories SET name = ? WHERE id = ?")
        .bind(new_name)
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| {
            map_unique_violation(e, format!("A category named '{new_name}' already exists"))
        })?;

    Ok(Category {
        id,
        name: new_name.to_string(),
    })
}

/// Delete a category by id.
///
/// # Errors
///
/// - [`DbError::NotFound`] when no category with `id` exists.
/// - [`DbError::Conflict`] when the category still has feeds assigned to it.
/// - [`DbError::Sqlx`]     for any other database error.
pub async fn delete(pool: &SqlitePool, id: i64) -> Result<(), DbError> {
    // Verify existence first so we can give a precise error.
    get(pool, id)
        .await?
        .ok_or_else(|| DbError::NotFound(format!("Category {id} not found")))?;

    // Reject deletion when feeds are still assigned.
    let feed_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM feeds WHERE category_id = ?")
        .bind(id)
        .fetch_one(pool)
        .await?;

    if feed_count > 0 {
        return Err(DbError::Conflict(format!(
            "Cannot delete category {id}: {feed_count} feed(s) are still assigned to it"
        )));
    }

    sqlx::query("DELETE FROM categories WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Map a UNIQUE constraint violation into [`DbError::Conflict`]; all other
/// errors pass through as [`DbError::Sqlx`].
fn map_unique_violation(e: sqlx::Error, conflict_msg: String) -> DbError {
    if let sqlx::Error::Database(ref db_err) = e {
        if db_err.message().contains("UNIQUE constraint failed") {
            return DbError::Conflict(conflict_msg);
        }
    }
    DbError::Sqlx(e)
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    async fn setup() -> Db {
        Db::open(":memory:").await.expect("in-memory db")
    }

    #[tokio::test]
    async fn create_and_list() {
        let db = setup().await;
        create(&db.pool, "Tech").await.unwrap();
        create(&db.pool, "News").await.unwrap();

        let cats = list(&db.pool).await.unwrap();
        // Should be alphabetical
        assert_eq!(cats.len(), 2);
        assert_eq!(cats[0].name, "News");
        assert_eq!(cats[1].name, "Tech");
    }

    #[tokio::test]
    async fn create_trims_whitespace() {
        let db = setup().await;
        let cat = create(&db.pool, "  Science  ").await.unwrap();
        assert_eq!(cat.name, "Science");
    }

    #[tokio::test]
    async fn create_empty_name_is_error() {
        let db = setup().await;
        let err = create(&db.pool, "   ").await.unwrap_err();
        assert!(matches!(err, DbError::Validation(_)));
    }

    #[tokio::test]
    async fn create_duplicate_name_is_conflict() {
        let db = setup().await;
        create(&db.pool, "Tech").await.unwrap();
        let err = create(&db.pool, "Tech").await.unwrap_err();
        assert!(matches!(err, DbError::Conflict(_)));
    }

    #[tokio::test]
    async fn get_existing() {
        let db = setup().await;
        let created = create(&db.pool, "Tech").await.unwrap();
        let fetched = get(&db.pool, created.id).await.unwrap();
        assert_eq!(fetched, Some(created));
    }

    #[tokio::test]
    async fn get_missing_returns_none() {
        let db = setup().await;
        let result = get(&db.pool, 999).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn rename_existing() {
        let db = setup().await;
        let cat = create(&db.pool, "Tec").await.unwrap();
        let renamed = rename(&db.pool, cat.id, "Tech").await.unwrap();
        assert_eq!(renamed.name, "Tech");
        assert_eq!(renamed.id, cat.id);
    }

    #[tokio::test]
    async fn rename_missing_is_not_found() {
        let db = setup().await;
        let err = rename(&db.pool, 999, "Whatever").await.unwrap_err();
        assert!(matches!(err, DbError::NotFound(_)));
    }

    #[tokio::test]
    async fn rename_to_empty_is_validation_error() {
        let db = setup().await;
        let cat = create(&db.pool, "Tech").await.unwrap();
        let err = rename(&db.pool, cat.id, "").await.unwrap_err();
        assert!(matches!(err, DbError::Validation(_)));
    }

    #[tokio::test]
    async fn rename_to_duplicate_is_conflict() {
        let db = setup().await;
        create(&db.pool, "Tech").await.unwrap();
        let other = create(&db.pool, "News").await.unwrap();
        let err = rename(&db.pool, other.id, "Tech").await.unwrap_err();
        assert!(matches!(err, DbError::Conflict(_)));
    }

    #[tokio::test]
    async fn delete_existing_empty_category() {
        let db = setup().await;
        let cat = create(&db.pool, "Temp").await.unwrap();
        delete(&db.pool, cat.id).await.unwrap();
        assert!(get(&db.pool, cat.id).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn delete_missing_is_not_found() {
        let db = setup().await;
        let err = delete(&db.pool, 999).await.unwrap_err();
        assert!(matches!(err, DbError::NotFound(_)));
    }
}
