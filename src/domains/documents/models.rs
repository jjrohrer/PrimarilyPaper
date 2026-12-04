use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::DocumentKind;

#[model]
pub(super) struct Document {
    pub id: Uuid,
    pub user_id: i64,
    pub team_id: Option<Uuid>,
    pub kind: DocumentKind,
    pub title: String,
    pub archived_at: Option<Timestamp>,
    pub standard: Option<String>,
    pub standard_hash: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
