use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub(super) struct ReviewInvitation {
    pub id: Uuid,
    pub team_id: Uuid,
    pub document_id: Uuid,
    pub version_id: Uuid,
    pub version: String,
    pub content_hash: String,
    pub title: String,
    pub invited_by: i64,
    pub name: String,
    pub email: String,
    pub organization: Option<String>,
    pub message: Option<String>,
    pub token_hash: String,
    pub viewed_at: Option<Timestamp>,
    pub responded_at: Option<Timestamp>,
    pub ready_to_sign: bool,
    pub proposals: i32,
    pub response: Option<String>,
    pub cluster_id: Option<Uuid>,
    pub update_sent_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ReviewInvitation {
    /// (ai) "Jane Doe (Acme, Inc.)": how the other side is named on suggestions and notes.
    pub(super) fn who(&self) -> String {
        match &self.organization {
            Some(organization) => format!("{} ({organization})", self.name),
            None => self.name.clone(),
        }
    }
}
