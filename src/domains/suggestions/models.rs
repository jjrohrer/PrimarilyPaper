use laravel::db::Json;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::{CommentDto, SuggestionStatus};
use crate::domains::documents::edits::Edit;

#[model]
pub(super) struct SuggestionCluster {
    pub id: Uuid,
    pub document_id: Uuid,
    pub base_version_id: Uuid,
    pub user_id: i64,
    pub reviewer: String,
    pub client: String,
    pub summary: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub(super) struct Suggestion {
    pub id: Uuid,
    pub suggestion_cluster_id: Uuid,
    pub position: i32,
    pub edit: Json<Edit>,
    pub rationale: String,
    pub status: SuggestionStatus,
    pub result_version_id: Option<Uuid>,
    /// (ai) Why it wasn't accepted, when the person rejecting said.
    pub decision_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub(super) struct ClusterComment {
    pub id: Uuid,
    pub suggestion_cluster_id: Uuid,
    pub author: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ClusterComment {
    pub(super) fn into_dto(self) -> CommentDto {
        CommentDto {
            id: self.id,
            author: self.author,
            body: self.body,
            created_at: self.created_at,
        }
    }
}
