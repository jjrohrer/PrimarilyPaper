use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::{InboxItemDto, InboxTone};

#[model]
pub(super) struct InboxItem {
    pub id: Uuid,
    pub user_id: i64,
    pub tone: InboxTone,
    pub title: String,
    pub body: Option<String>,
    pub link: Option<String>,
    pub read_at: Option<Timestamp>,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl InboxItem {
    pub(super) fn into_dto(self) -> InboxItemDto {
        InboxItemDto {
            id: self.id,
            tone: self.tone,
            title: self.title,
            body: self.body,
            link: self.link,
            read: self.read_at.is_some(),
            archived: self.archived_at.is_some(),
            created_at: self.created_at,
        }
    }
}
