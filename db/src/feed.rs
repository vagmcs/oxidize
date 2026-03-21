use spacetimedb::{ReducerContext, Table, Timestamp, reducer, table};

use crate::article::{Article, article};
use crate::category::category;

#[table(accessor = feed, public)]
pub struct Feed {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub url: String,
    pub title: String,
    #[index(btree)]
    pub category_id: u64,
    pub last_fetched: Timestamp,
}

#[reducer]
pub fn add_feed(
    ctx: &ReducerContext,
    url: String,
    title: String,
    category_id: u64,
    now: Timestamp,
) -> Result<(), String> {
    if url.is_empty() {
        return Err("Feed URL must not be empty".to_string());
    }
    ctx.db
        .category()
        .id()
        .find(category_id)
        .ok_or_else(|| format!("Category {category_id} not found"))?;

    ctx.db.feed().insert(Feed {
        id: 0,
        url,
        title,
        category_id,
        last_fetched: now,
    });
    Ok(())
}

#[reducer]
pub fn delete_feed(ctx: &ReducerContext, id: u64) -> Result<(), String> {
    ctx.db
        .feed()
        .id()
        .find(id)
        .ok_or_else(|| format!("Feed {id} not found"))?;

    // Cascade: delete all articles belonging to this feed first.
    let article_ids: Vec<u64> = ctx
        .db
        .article()
        .feed_id()
        .filter(id)
        .map(|a: Article| a.id)
        .collect();
    for article_id in article_ids {
        ctx.db.article().id().delete(article_id);
    }

    ctx.db.feed().id().delete(id);
    Ok(())
}

#[reducer]
pub fn move_feed_to_category(
    ctx: &ReducerContext,
    feed_id: u64,
    category_id: u64,
) -> Result<(), String> {
    let mut feed = ctx
        .db
        .feed()
        .id()
        .find(feed_id)
        .ok_or_else(|| format!("Feed {feed_id} not found"))?;
    ctx.db
        .category()
        .id()
        .find(category_id)
        .ok_or_else(|| format!("Category {category_id} not found"))?;

    feed.category_id = category_id;
    ctx.db.feed().id().update(feed);
    Ok(())
}

#[reducer]
pub fn update_feed_last_fetched(
    ctx: &ReducerContext,
    feed_id: u64,
    now: Timestamp,
) -> Result<(), String> {
    let mut feed = ctx
        .db
        .feed()
        .id()
        .find(feed_id)
        .ok_or_else(|| format!("Feed {feed_id} not found"))?;

    feed.last_fetched = now;
    ctx.db.feed().id().update(feed);
    Ok(())
}
