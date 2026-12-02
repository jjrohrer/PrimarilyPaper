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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Version {
    pub(super) fn into_dto(self) -> VersionDto {
        VersionDto {
            id: self.id,
            number: format!("{}.{}.{}", self.major, self.minor, self.build),
            status: self.status,
            snapshot: self.snapshot,
            canonical_text: self.canonical_text,
            content_hash: self.content_hash,
        }
    }
}
