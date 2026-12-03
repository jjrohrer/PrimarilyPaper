use super::InboxItemDto;
use super::models::InboxItem;
use crate::models::User;

pub async fn unread_count(user: &User) -> laravel::Result<i64> {
    Ok(InboxItem::query()
        .filter(InboxItem::user_id.eq(user.id))
        .filter(InboxItem::read_at.is_null())
        .filter(InboxItem::archived_at.is_null())
        .count()
        .await? as i64)
}

/// (ai) The person's newest notes in the inbox, unread and read together, newest first.
pub async fn recent(user: &User, limit: u64) -> laravel::Result<Vec<InboxItemDto>> {
    list(user, false, limit).await
}

/// (ai) The person's archived notes, newest first.
pub async fn archived(user: &User, limit: u64) -> laravel::Result<Vec<InboxItemDto>> {
    list(user, true, limit).await
}

async fn list(user: &User, archived: bool, limit: u64) -> laravel::Result<Vec<InboxItemDto>> {
    let query = InboxItem::query().filter(InboxItem::user_id.eq(user.id));
    let query = if archived {
        query.filter(InboxItem::archived_at.is_not_null())
    } else {
        query.filter(InboxItem::archived_at.is_null())
    };
    let items = query.order_by(InboxItem::created_at.desc()).limit(limit).get().await?;

    Ok(items.into_iter().map(InboxItem::into_dto).collect())
}
