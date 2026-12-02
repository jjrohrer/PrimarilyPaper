use laravel::db::Json;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::{FindingDto, ReviewDto};

#[model]
pub(super) struct Review {
    pub id: Uuid,
    pub version_id: Uuid,
    pub user_id: i64,
    pub reviewer: String,
    pub client: String,
    pub reviewed_hash: String,
    pub summary: String,
    pub findings: Json<Vec<FindingDto>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Review {
    pub(super) fn into_dto(self) -> ReviewDto {
        ReviewDto {
            id: self.id,
            version_id: self.version_id,
            reviewer: self.reviewer,
            client: self.client,
            reviewed_hash: self.reviewed_hash,
            summary: self.summary,
            findings: self.findings.0,
            created_at: self.created_at,
        }
    }
}
