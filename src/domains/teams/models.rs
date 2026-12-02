use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::TeamRole;

#[model]
pub(super) struct Team {
    pub id: Uuid,
    pub name: String,
    #[default]
    pub personal: bool,
    pub owner_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub(super) struct TeamMember {
    pub id: i64,
    pub team_id: Uuid,
    pub user_id: i64,
    pub role: TeamRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub(super) struct TeamInvitation {
    pub id: Uuid,
    pub team_id: Uuid,
    pub email: String,
    pub role: TeamRole,
    pub invited_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
