//! (ai) Counterparty review: before anyone signs, the other side reads one exact published version through an
//! emailed link (no account needed) and either proposes changes, each with a reason, or says it's ready to sign.
//! Their proposals arrive as a suggestion cluster, so the sender accepts or rejects them on the Suggestions page just
//! like an AI's; nothing changes until they do. On standard terms the other side proposes Changes (replace, add to
//! or remove a section), never edits to the standard itself.

pub mod mail;
mod models;
pub mod ops;
pub mod pages;
pub mod review_pages;
pub mod status;
pub mod update_pages;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::domains::documents::blocks::{Effect, SectionDto};
use crate::domains::hashing::FingerprintDto;
use crate::domains::suggestions::SuggestionStatus;

/// (ai) Who to invite, and an optional note that goes in the email.
#[derive(Clone, Debug, PartialEq)]
pub struct NewInvitationDto {
    pub name: String,
    pub email: String,
    pub organization: Option<String>,
    pub message: Option<String>,
}

/// (ai) One invitation as the sender follows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InvitationDto {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub organization: Option<String>,
    pub version: String,
    pub invited_by: String,
    pub sent_at: Timestamp,
    pub viewed_at: Option<Timestamp>,
    pub responded_at: Option<Timestamp>,
    pub ready_to_sign: bool,
    pub proposals: i32,
    pub response: Option<String>,
    /// (ai) What the sender decided on each of their latest proposals.
    pub decisions: Vec<DecisionDto>,
    pub update_sent_at: Option<Timestamp>,
    /// (ai) A version published since they were sent theirs, which an update would move their link to.
    pub newer_version: Option<String>,
}

/// (ai) One of the other side's proposals and what became of it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DecisionDto {
    /// (ai) Where: "A new Change (replaces Section 1)", "Cover Page: Party 2", "Section 3".
    pub section: String,
    /// (ai) Their proposed text, as it would read.
    pub text: String,
    pub reason: String,
    pub status: SuggestionStatus,
}

/// (ai) An agreement's counterparty review page: what would be sent, and every invitation so far.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReviewPageDto {
    pub id: Uuid,
    pub title: String,
    /// (ai) The newest published version, which an invitation would pin; None until something is published.
    pub sendable: Option<String>,
    pub invitations: Vec<InvitationDto>,
}

/// (ai) The other side's latest answer, as they see it on their page.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ResponseDto {
    pub responded_at: Timestamp,
    pub ready_to_sign: bool,
    pub proposals: i32,
    pub response: Option<String>,
}

/// (ai) What the other side sees behind their link: the exact version, and how they may propose changes to it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReviewerViewDto {
    pub action: String,
    pub title: String,
    pub version: String,
    pub sent_by: String,
    pub message: Option<String>,
    /// (ai) The standard terms the agreement is built on: their sections take Changes, not rewording.
    pub standard: Option<String>,
    pub sections: Vec<SectionDto>,
    pub fingerprint: FingerprintDto,
    pub responded: Option<ResponseDto>,
    pub decisions: Vec<DecisionDto>,
}

/// (ai) One change the other side proposes to a section, as they typed it. On standard terms `effect` says whether
/// their text replaces the section, adds to it, or the section is removed; elsewhere the text rewords the section.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ProposalDto {
    pub section_id: String,
    #[serde(default)]
    pub effect: Option<Effect>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub reason: String,
}

#[derive(Debug, thiserror::Error)]
pub enum InviteRefusal {
    #[error("Publish a version first: the other side reviews a fixed, published version.")]
    NotPublished,
}

#[derive(Debug, thiserror::Error)]
pub enum UpdateRefusal {
    #[error("There's nothing to tell them yet: they haven't proposed anything, and no newer version is published.")]
    NothingToTell,
}

#[derive(Debug, thiserror::Error)]
pub enum RespondRefusal {
    #[error("Propose at least one change, or say it's ready to sign.")]
    Empty,
    #[error("Proposal {position}: {problem}")]
    Invalid { position: usize, problem: String },
}
