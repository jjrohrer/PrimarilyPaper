use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::ApiTokenDto;

#[model]
pub(super) struct ApiToken {
    pub id: Uuid,
    pub user_id: i64,
    pub team_id: Uuid,
    pub name: String,
    pub token_hash: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ApiToken {
    pub(super) fn into_dto(self) -> ApiTokenDto {
        ApiTokenDto {
            id: self.id,
            name: self.name,
            team_id: self.team_id,
            last_used_at: self.last_used_at,
            created_at: self.created_at,
        }
    }
}
