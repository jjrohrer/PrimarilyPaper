use laravel::model::create;
use laravel::str::Uuid;

use super::NewInboxItemDto;
use super::models::InboxItem;
use crate::models::User;

/// (ai) Puts a note in someone's inbox.
pub async fn deliver(user_id: i64, item: NewInboxItemDto) -> laravel::Result<()> {
    create!(InboxItem {
        user_id,
        tone: item.tone,
        title: item.title,
        body: item.body,
        link: item.link,
    })
    .await?;

    Ok(())
}

/// (ai) Marks one of the person's notes read and returns where it leads. None when it isn't theirs.
pub async fn open(user: &User, id: Uuid) -> laravel::Result<Option<Option<String>>> {
    let Some(item) = InboxItem::query()
        .filter(InboxItem::id.eq(id))
        .filter(InboxItem::user_id.eq(user.id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    if item.read_at.is_none() {
        InboxItem::query()
            .filter(InboxItem::id.eq(id))
            .update()
            .read_at(laravel::now())
            .await?;
    }

    Ok(Some(item.link))
}

pub async fn mark_all_read(user: &User) -> laravel::Result<()> {
    InboxItem::query()
        .filter(InboxItem::user_id.eq(user.id))
        .filter(InboxItem::read_at.is_null())
        .update()
        .read_at(laravel::now())
        .await?;

    Ok(())
}
