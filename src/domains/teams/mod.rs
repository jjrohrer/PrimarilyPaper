//! (ai) Teams: who owns agreements. Every user gets a personal team on sign-up and can create more, invite
//! people by email, and switch which team they are working in. Agreements, tokens and AI reviews all belong
//! to a team, so a Sender's colleagues see the same work.

pub mod mail;
mod models;
pub mod ops;
pub mod pages;
pub mod status;

use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::prelude::Enum)]
#[serde(rename_all = "snake_case")]
pub enum TeamRole {
    Owner,
    Member,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TeamDto {
    pub id: Uuid,
    pub name: String,
    pub personal: bool,
    pub role: TeamRole,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MemberDto {
    pub user_id: i64,
    pub name: String,
    pub email: String,
    pub role: TeamRole,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InvitationDto {
    pub id: Uuid,
    pub email: String,
    pub role: TeamRole,
}

/// (ai) What inviting someone did: they already had an account and joined, or an invitation now waits for them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub enum InviteOutcomeDto {
    Joined,
    Invited,
    AlreadyMember,
}
