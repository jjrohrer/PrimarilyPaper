//! (ai) Counterparty review: before anyone signs, the other side reads one exact published version through an
//! emailed link (no account needed) and either proposes changes, each with a reason, or says it's ready to sign.
//! Their proposals arrive as a suggestion cluster, so the sender accepts or rejects them on the Suggestions page just
//! like an AI's; nothing changes until they do. On standard terms the other side proposes Changes (replace, add to
//! or remove a section), never edits to the standard itself. Someone who hasn't answered can be reminded (by hand
//! once a day, or automatically after three quiet days, twice at most), and an invitation can be withdrawn, after
//! which their link only says so. Someone invited who has an account with that email also hears about it in the app
//! and can review at `/review-requests/{id}`, without the emailed link.
//!
//! The sender's own advisor (their lawyer, usually) is invited the same way but works only from a signed-in account:
//! their proposals land on the Suggestions page as "Dana Lee (your advisor)", and they're never asked whether it's
//! ready to sign or who signs. They see only the agreement they were asked about, never the team's others.

pub mod account_pages;
pub mod decline_pages;
pub mod draft_pages;
pub mod mail;
mod models;
pub mod newest_pages;
pub mod ops;
pub mod pages;
pub mod reminder_pages;
pub mod review_pages;
pub mod status;
pub mod update_pages;
pub mod withdrawal_pages;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::domains::documents::blocks::{Effect, SectionDto};
use crate::domains::documents::changes::NetChangeDto;
use crate::domains::hashing::FingerprintDto;
use crate::domains::suggestions::SuggestionStatus;

/// (ai) How the other side is reached: the token from their emailed link, or their signed-in account (whose verified
/// email is the one invited) and the invitation's id.
#[derive(Clone, Copy)]
pub enum ReviewerKey<'a> {
    Token(&'a str),
    Account(&'a crate::models::User, Uuid),
}

/// (ai) Who to invite, and an optional note that goes in the email.
#[derive(Clone, Debug, PartialEq)]
pub struct NewInvitationDto {
    pub name: String,
    pub email: String,
    pub organization: Option<String>,
    pub message: Option<String>,
    /// (ai) The sender's own advisor, not the other side: suggests changes only.
    pub advisor: bool,
    /// (ai) The sender shares the link themselves; nothing is emailed and `email` may be empty.
    pub by_link: bool,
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
    pub reminded_at: Option<Timestamp>,
    pub reminders: i32,
    /// (ai) Whether the sender's team can send a reminder now: they haven't answered, and weren't emailed today.
    pub can_remind: bool,
    pub withdrawn_at: Option<Timestamp>,
    pub advisor: bool,
    /// (ai) When they said they won't proceed (their reason is `response`).
    pub declined_at: Option<Timestamp>,
    /// (ai) Shared by the sender as a link: no emails, so no reminders.
    pub by_link: bool,
}

/// (ai) For someone asked to sign a version after they reviewed an earlier one: what changed since the version they
/// answered on, what became of their proposals, and their review page.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SinceReviewDto {
    pub since: String,
    pub changes: Vec<NetChangeDto>,
    pub version_notes: Vec<crate::domains::documents::VersionNoteDto>,
    pub decisions: Vec<DecisionDto>,
    /// (ai) Their review page; None when the baseline is a version they only opened to sign, not a review.
    pub review_url: Option<String>,
}

/// (ai) One of the other side's proposals and what became of it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DecisionDto {
    /// (ai) Where: "A new Change (replaces Section 1)", "Cover Page: Party 2", "Section 3".
    pub section: String,
    /// (ai) Their proposed text, as it would read.
    pub text: String,
    pub reason: String,
    /// (ai) The sender's reason for not accepting it, shown under the proposal it answers.
    pub answer: Option<String>,
    pub status: SuggestionStatus,
    /// (ai) What the newest published version actually says, judged against their proposal, so a decision never
    /// claims more than the agreement does (a lawyer found "Accepted: 3 years" beside a version that said 2).
    pub outcome: Outcome,
    /// (ai) The published text, when it differs from what they proposed.
    pub published_text: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// (ai) Accepted, and published as proposed.
    Accepted,
    /// (ai) Accepted into a draft that hasn't been published yet.
    AcceptedNotPublished,
    /// (ai) Accepted, then edited before publishing: the published text differs.
    AcceptedWithChanges,
    /// (ai) Not accepted as a suggestion, but the published text says what they proposed.
    Adopted,
    NotAccepted,
    /// (ai) Closed because another proposal for the same section was accepted, not judged on its own.
    Overtaken,
    Open,
}

/// (ai) An agreement someone outside the team was asked about (to review or to sign), for that person's agreement
/// list: where it stands, and the page to open.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SharedDto {
    /// (ai) The agreement, so one listed as waiting for the viewer's signature isn't listed twice.
    pub document_id: Uuid,
    pub title: String,
    pub version: String,
    pub sent_by: String,
    /// (ai) "Waiting for your review", "You answered: 2 proposals", "Withdrawn"…
    pub state: String,
    pub link: String,
    pub at: Timestamp,
}

/// (ai) An agreement waiting for the viewer's review, for the agreement list.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReviewWaitingDto {
    pub invitation_id: Uuid,
    pub document_id: Uuid,
    pub title: String,
    pub version: String,
    pub sent_by: String,
    /// (ai) Asked as the sender's advisor: the list says "advice", not "review".
    pub advisor: bool,
}

/// (ai) An agreement's counterparty review page: what would be sent, and every invitation so far.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReviewPageDto {
    pub id: Uuid,
    pub title: String,
    /// (ai) The newest published version, which an invitation would pin; None until something is published.
    pub sendable: Option<String>,
    /// (ai) The newest version everyone signed: a review of it is refused, so the form gives way to a note.
    pub signed_version: Option<String>,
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
    /// (ai) When the sender withdrew the invitation; the page then shows only that, not the text.
    pub withdrawn_at: Option<Timestamp>,
    /// (ai) The sender's comments on the proposals they last sent, so the negotiation stays here.
    pub notes: Vec<NoteDto>,
    /// (ai) On a newer version than the one they last answered on: what changed since, section by section.
    pub changes_since: Option<ChangesSinceDto>,
    /// (ai) Whether its Standard Terms are word for word the published standard it names.
    pub standard_check: Option<crate::domains::templates::StandardCheckDto>,
    /// (ai) The signer they named last time, or themselves, to start the "Who will sign" fields from.
    pub signatory: SignatoryDto,
    /// (ai) The version they were asked about is signed by all parties: nothing left to review.
    pub signed: bool,
    /// (ai) Their unsent work, saved on the server as they go, and when it was last saved.
    pub draft: Option<ReviewDraftDto>,
    pub draft_saved_at: Option<Timestamp>,
    /// (ai) A version published after the one they were sent, which they may move their review to. While it's set,
    /// "ready to sign" would approve an out-of-date version, so the page offers the newer one instead.
    pub newer_version: Option<String>,
    /// (ai) They advise the sender: the page offers proposals and a note, never "ready to sign" or who signs.
    pub advisor: bool,
    /// (ai) When they said they won't proceed: the page then shows only that, with their reason.
    pub declined_at: Option<Timestamp>,
    pub declined_reason: Option<String>,
}

/// (ai) A comment from the sender's side on the other side's proposals.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NoteDto {
    pub author: String,
    pub body: String,
    pub created_at: Timestamp,
}

/// (ai) What changed between the version they last reviewed and the one in front of them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChangesSinceDto {
    pub since: String,
    pub changes: Vec<NetChangeDto>,
    /// (ai) The publisher's notes on the versions in between: why, beside what.
    pub notes: Vec<crate::domains::documents::VersionNoteDto>,
}

/// (ai) Who the reviewer says will sign for their side.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SignatoryDto {
    pub name: String,
    pub email: String,
    pub title: Option<String>,
}

/// (ai) One change the other side proposes to a section, as they typed it. On standard terms `effect` says whether
/// their text replaces the section, adds to it, or the section is removed; elsewhere the text rewords the section.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProposalDto {
    pub section_id: String,
    #[serde(default)]
    pub effect: Option<Effect>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub reason: String,
}

/// (ai) The reviewer's work in progress, saved as they go: the proposals added so far, the note to the sender, and a
/// proposal still being written. Not an answer and not a version: the sender sees none of it until it is sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReviewDraftDto {
    #[serde(default)]
    pub proposals: Vec<ProposalDto>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub open: Option<ProposalDto>,
}

#[derive(Debug, thiserror::Error)]
pub enum InviteRefusal {
    #[error("Only a published version can be sent for review. Publish a version first.")]
    NotPublished,
    #[error("Version {0} is already signed by all parties. Publish a new version to request a review.")]
    AlreadySigned(String),
    #[error("Your advisor signs in to review, so they need an email address rather than a link.")]
    AdvisorByLink,
}

#[derive(Debug, thiserror::Error)]
pub enum UpdateRefusal {
    #[error("You withdrew this invitation, so there's no one to update.")]
    Withdrawn,
    #[error("There's nothing to tell them yet: they haven't proposed anything, and no newer version is published.")]
    NothingToTell,
}

#[derive(Debug, thiserror::Error)]
pub enum RespondRefusal {
    #[error("{0} withdrew this request for review, so it can't be answered any more.")]
    Withdrawn(String),
    #[error("Propose at least one change, or say it's ready to sign.")]
    Empty,
    #[error("Propose at least one change, or write a note.")]
    EmptyAdvice,
    #[error("You told {0} you won't proceed, so this review is closed.")]
    Declined(String),
    #[error("Proposal {position}: {problem}")]
    Invalid { position: usize, problem: String },
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum RemindRefusal {
    #[error("You withdrew this invitation, so there's no one to remind.")]
    Withdrawn,
    #[error("{0} has already answered.")]
    Answered(String),
    #[error("{0} was emailed in the last day. You can remind them once a day.")]
    TooSoon(String),
    #[error("You shared a link with {0} yourself, so there's no email to remind them with.")]
    ByLink(String),
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum WithdrawRefusal {
    #[error("This invitation was already withdrawn.")]
    Already,
}
