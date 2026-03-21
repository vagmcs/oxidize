use spacetimedb::{ReducerContext, Table, reducer, table};

use crate::feed::feed;

#[table(accessor = category, public)]
pub struct Category {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub name: String,
}

#[reducer]
pub fn create_category(ctx: &ReducerContext, name: String) -> Result<(), String> {
    if name.is_empty() {
        return Err("Category name must not be empty".to_string());
    }
    ctx.db.category().insert(Category { id: 0, name });
    Ok(())
}

#[reducer]
pub fn rename_category(ctx: &ReducerContext, id: u64, new_name: String) -> Result<(), String> {
    if new_name.is_empty() {
        return Err("Category name must not be empty".to_string());
    }
    let mut row = ctx
        .db
        .category()
        .id()
        .find(id)
        .ok_or_else(|| format!("Category {id} not found"))?;
    row.name = new_name;
    ctx.db.category().id().update(row);
    Ok(())
}

#[reducer]
pub fn delete_category(ctx: &ReducerContext, id: u64) -> Result<(), String> {
    ctx.db
        .category()
        .id()
        .find(id)
        .ok_or_else(|| format!("Category {id} not found"))?;

    let has_feeds = ctx.db.feed().category_id().filter(id).next().is_some();
    if has_feeds {
        return Err(format!(
            "Cannot delete category {id}: it still has feeds assigned to it"
        ));
    }

    ctx.db.category().id().delete(id);
    Ok(())
}
