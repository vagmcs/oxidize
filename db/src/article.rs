use spacetimedb::{ReducerContext, Table, Timestamp, reducer, table};

#[table(accessor = article, public)]
pub struct Article {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[index(btree)]
    pub feed_id: u64,
    #[unique]
    pub guid: String,
    pub title: String,
    pub link: String,
    pub content: Option<String>,
    pub author: Option<String>,
    pub published_at: Option<Timestamp>,
    pub is_read: bool,
    pub is_starred: bool,
}

#[reducer]
pub fn upsert_article(
    ctx: &ReducerContext,
    feed_id: u64,
    guid: String,
    title: String,
    link: String,
    content: Option<String>,
    author: Option<String>,
    published_at: Option<Timestamp>,
) -> Result<(), String> {
    // Idempotent: skip silently if the article already exists.
    if ctx.db.article().guid().find(&guid).is_some() {
        return Ok(());
    }

    ctx.db.article().insert(Article {
        id: 0,
        feed_id,
        guid,
        title,
        link,
        content,
        author,
        published_at,
        is_read: false,
        is_starred: false,
    });
    Ok(())
}

#[reducer]
pub fn mark_article_read(ctx: &ReducerContext, id: u64, is_read: bool) -> Result<(), String> {
    let mut article = ctx
        .db
        .article()
        .id()
        .find(id)
        .ok_or_else(|| format!("Article {id} not found"))?;

    article.is_read = is_read;
    ctx.db.article().id().update(article);
    Ok(())
}

#[reducer]
pub fn mark_article_starred(ctx: &ReducerContext, id: u64, is_starred: bool) -> Result<(), String> {
    let mut article = ctx
        .db
        .article()
        .id()
        .find(id)
        .ok_or_else(|| format!("Article {id} not found"))?;

    article.is_starred = is_starred;
    ctx.db.article().id().update(article);
    Ok(())
}

#[reducer]
pub fn delete_articles_for_feed(ctx: &ReducerContext, feed_id: u64) -> Result<(), String> {
    let article_ids: Vec<u64> = ctx
        .db
        .article()
        .feed_id()
        .filter(feed_id)
        .map(|a| a.id)
        .collect();
    for article_id in article_ids {
        ctx.db.article().id().delete(article_id);
    }
    Ok(())
}
