use super::InboxItemDto;
use super::models::InboxItem;
use crate::models::User;

pub async fn unread_count(user: &User) -> laravel::Result<i64> {
    Ok(InboxItem::query()
        .filter(InboxItem::user_id.eq(user.id))
        .filter(InboxItem::read_at.is_null())
        .count()
        .await? as i64)
}

/// (ai) The person's newest notes, unread and read together, newest first.
pub async fn recent(user: &User, limit: u64) -> laravel::Result<Vec<InboxItemDto>> {
    let items = InboxItem::query()
        .filter(InboxItem::user_id.eq(user.id))
        .order_by(InboxItem::created_at.desc())
        .limit(limit)
        .get()
        .await?;

    Ok(items.into_iter().map(InboxItem::into_dto).collect())
}
