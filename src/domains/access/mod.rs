//! (ai) Access: who is calling, and for which team. Personal API tokens are stored only as SHA-256 and each
//! acts for one user in one team; an MCP client sends one as a bearer token. People create and revoke them
//! on their profile page. Browser-based OAuth for MCP comes later and replaces the copy-paste step.

mod console;
mod guard;
mod models;
pub mod ops;
pub mod status;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

pub use guard::ApiTokens;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApiTokenDto {
    pub id: Uuid,
    pub name: String,
    pub team_id: Uuid,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

/// (ai) A token as it is shown exactly once, right after it is issued.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssuedTokenDto {
    pub plain_token: String,
    pub connect_command: String,
}
