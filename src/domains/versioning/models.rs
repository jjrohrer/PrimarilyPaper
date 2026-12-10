use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::{VersionDto, VersionStatus};

#[model]
pub(super) struct Version {
    pub id: Uuid,
    pub versionable_type: String,
    pub versionable_id: Uuid,
    pub major: i32,
    pub minor: i32,
    pub build: i32,
    pub status: VersionStatus,
    pub snapshot: serde_json::Value,
    pub canonical_text: String,
    pub content_hash: String,
    pub collapses_from_id: Option<Uuid>,
    pub collapses_to_id: Option<Uuid>,
    #[default]
    pub collapsed_count: i32,
    pub published_by: Option<i64>,
    pub author_id: Option<i64>,
    pub summary: Option<String>,
    pub proposed_by: Option<String>,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Version {
    pub(super) fn number(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.build)
    }

    pub(super) fn into_dto(self) -> VersionDto {
        VersionDto {
            id: self.id,
            number: self.number(),
            status: self.status,
            snapshot: self.snapshot,
            canonical_text: self.canonical_text,
            content_hash: self.content_hash,
            created_at: self.created_at,
            author_id: self.author_id.or(self.published_by),
            summary: self.summary,
            proposed_by: self.proposed_by,
            note: self.note,
        }
    }
}
