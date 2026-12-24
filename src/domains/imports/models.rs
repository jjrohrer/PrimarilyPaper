use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// (ai) An old contract's file exactly as uploaded, with the agreement converted from it.
#[model]
pub(super) struct Original {
    pub id: Uuid,
    pub team_id: Uuid,
    pub document_id: Uuid,
    /// (ai) The name the uploader's computer gave the file: shown and offered on download, never used as a path.
    pub file_name: String,
    pub format: String,
    pub size: i64,
    pub sha256: String,
    pub contents: Vec<u8>,
    pub uploaded_by: i64,
    pub checked_at: Option<Timestamp>,
    pub checked_by: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
