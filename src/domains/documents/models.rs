use laravel::db::Json;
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
    pub engagement_id: Option<Uuid>,
    /// (ai) The agreement this one was copied from, and the version copied.
    pub source_document_id: Option<Uuid>,
    pub source_version_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// (ai) One person's uncommitted typing in one section of a document (see `ops::keep_working_copy`).
#[model]
pub(super) struct WorkingCopy {
    pub id: Uuid,
    pub document_id: Uuid,
    pub user_id: i64,
    pub base_version_id: Uuid,
    pub block_id: String,
    pub edit: Json<super::WorkingEditDto>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// (ai) One editor tab open on a document (see `ops::keep_presence`).
#[model]
pub(super) struct EditorPresence {
    pub id: Uuid,
    pub document_id: Uuid,
    pub user_id: i64,
    pub tab: Uuid,
    pub block_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
