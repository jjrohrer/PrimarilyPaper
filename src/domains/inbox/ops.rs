use laravel::model::create;
use laravel::str::Uuid;
use laravel::time::Timestamp;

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

/// (ai) Marks someone's unread notes that lead to `link` as read: the thing they were about has been done (a
/// "Please sign" once they've signed, a "Please review" once they've answered).
pub async fn mark_read_leading_to(user_id: i64, link: &str) -> laravel::Result<()> {
    InboxItem::query()
        .filter(InboxItem::user_id.eq(user_id))
        .filter(InboxItem::link.eq(link))
        .filter(InboxItem::read_at.is_null())
        .update()
        .read_at(laravel::now())
        .await?;

    Ok(())
}

pub async fn mark_all_read(user: &User) -> laravel::Result<()> {
    InboxItem::query()
        .filter(InboxItem::user_id.eq(user.id))
        .filter(InboxItem::read_at.is_null())
        .filter(InboxItem::archived_at.is_null())
        .update()
        .read_at(laravel::now())
        .await?;

    Ok(())
}

/// (ai) Marks a note unread again. False when it isn't theirs.
pub async fn mark_unread(user: &User, id: Uuid) -> laravel::Result<bool> {
    let changed = InboxItem::query()
        .filter(InboxItem::id.eq(id))
        .filter(InboxItem::user_id.eq(user.id))
        .update()
        .read_at(None::<Timestamp>)
        .await?;

    Ok(changed > 0)
}

/// (ai) Archives a note (which also counts as read) or brings it back. False when it isn't theirs.
pub async fn set_archived(user: &User, id: Uuid, archived: bool) -> laravel::Result<bool> {
    let mine = || {
        InboxItem::query()
            .filter(InboxItem::id.eq(id))
            .filter(InboxItem::user_id.eq(user.id))
    };
    let changed = if archived {
        mine().update().archived_at(laravel::now()).await?;
        mine()
            .filter(InboxItem::read_at.is_null())
            .update()
            .read_at(laravel::now())
            .await?;
        mine().count().await?
    } else {
        mine().update().archived_at(None::<Timestamp>).await?
    };

    Ok(changed > 0)
}
