//! (ai) Suggestions: AIs propose edits, people decide. One AI pass arrives as a cluster (a summary plus one or
//! more suggestions: reword, move or delete a section). Each suggestion is anchored to a block id and to the
//! version it was made against, so clusters from several MCP clients can coexist. People accept or reject
//! one suggestion or the whole cluster, and comment on a cluster; an AI can read and answer those comments.
//! Accepting saves the next draft version; competing suggestions for the same section are superseded.

pub mod cluster_pages;
pub mod comment_pages;
mod models;
pub mod ops;
pub mod pages;

pub mod status;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::domains::documents::diff::WordChangeDto;
use crate::domains::documents::edits::Edit;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::prelude::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SuggestionStatus {
    Open,
    Accepted,
    Rejected,
    Superseded,
}

/// (ai) What a person decided about one suggestion or a whole cluster.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::prelude::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Accept,
    Reject,
    /// (ai) Undo a rejection: the suggestion is open again.
    Reopen,
}

/// (ai) One proposed change as it arrives, before it is checked against the agreement.
#[derive(Clone, Debug)]
pub struct NewSuggestionDto {
    pub edit: Edit,
    pub rationale: String,
}

#[derive(Clone, Debug)]
pub struct NewClusterDto {
    pub reviewer: String,
    pub client: String,
    pub reviewed_hash: String,
    pub summary: String,
    pub suggestions: Vec<NewSuggestionDto>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CommentDto {
    pub id: Uuid,
    pub author: String,
    pub body: String,
    pub created_at: Timestamp,
}

/// (ai) A suggestion as a person reviews it: what it would do, against the agreement as it reads now.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SuggestionViewDto {
    pub id: Uuid,
    pub position: i32,
    pub kind: &'static str,
    pub section_id: String,
    pub section: Option<String>,
    pub rationale: String,
    pub status: SuggestionStatus,
    pub words: Vec<WordChangeDto>,
    pub moves_to: Option<String>,
    pub removes: Vec<String>,
    /// (ai) For a rename: what it renames and in how many places.
    pub renames: Option<String>,
    pub conflict: Option<String>,
    /// (ai) Why it wasn't accepted, when the person rejecting said.
    pub decision_reason: Option<String>,
    /// (ai) Who else has an open proposal for the same section or Cover Page field: accepting one closes the others.
    pub competing: Vec<String>,
}

/// (ai) What a suggestion is "about", for spotting clashes: the section a new Change amends, else the section it edits.
/// Two proposals with the same key can't both be accepted as written.
pub(crate) fn clash_key(edit: &crate::domains::documents::edits::Edit) -> &str {
    match edit {
        crate::domains::documents::edits::Edit::AddChange { target, .. } => target,
        other => other.section_id(),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClusterViewDto {
    pub id: Uuid,
    pub reviewer: String,
    pub client: String,
    pub summary: String,
    pub base_version: String,
    pub created_at: Timestamp,
    pub open_count: usize,
    pub suggestions: Vec<SuggestionViewDto>,
    pub comments: Vec<CommentDto>,
}

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum SuggestionRefusal {
    #[error(
        "The agreement changed since you read it: you read {reviewed}, the current version's hash is {current}. Read it again first."
    )]
    StaleHash { reviewed: String, current: String },
    #[error("A cluster needs a summary and at least one suggestion.")]
    Empty,
    #[error("Suggestion {position}: {problem}")]
    Invalid { position: usize, problem: String },
    #[error("This suggestion is already {0}.")]
    NotOpen(String),
    #[error("Section {section} changed after this suggestion was made. Ask for a fresh suggestion.")]
    ChangedSince { section: String },
    #[error("It no longer applies: {0}")]
    NoLongerApplies(String),
    #[error("A comment needs some text.")]
    EmptyComment,
    #[error("No such suggestion or cluster on this agreement.")]
    NotFound,
}
