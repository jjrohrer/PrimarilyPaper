use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub(super) struct IssuedPdf {
    pub id: Uuid,
    pub sha256: String,
    pub document_id: Uuid,
    pub version: String,
    pub content_hash: String,
    pub signed: bool,
    pub record_number: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
