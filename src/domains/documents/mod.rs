//! (ai) Documents: agreements, standards and reusable clauses, each a tree of blocks. Content is stored
//! only as versions in the versioning domain; this domain owns the document record and the block compiler.

pub mod archive_pages;
pub mod blocks;
pub mod changes;
pub mod comparison_pages;
pub mod copy_pages;
pub mod diff;
pub mod draft_pages;
pub mod editor_pages;
pub mod edits;
pub mod merge;
mod models;
pub mod ops;
pub mod pages;
pub mod presence_pages;
pub mod publication_pages;
pub mod redline;
pub mod restore_pages;
pub mod status;
pub mod term_rename_pages;
pub mod terms;
pub mod working_copy_pages;

use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::domains::versioning::{VersionStatus, VersionableDto};
use blocks::{CompiledDto, SectionDto};
use changes::NetChangeDto;

pub const VERSIONABLE_ALIAS: &str = "document";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::prelude::Enum)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    Agreement,
    Standard,
    Clause,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DocumentSummaryDto {
    pub id: Uuid,
    pub team_id: Option<Uuid>,
    pub kind: DocumentKind,
    pub title: String,
    pub version: String,
    pub content_hash: String,
    /// (ai) The version readers see, once something has been published.
    pub published: Option<String>,
    /// (ai) The engagement (client, employee, contractor) it's filed under, if any.
    pub engagement_id: Option<Uuid>,
    /// (ai) For a copy: the agreement and version it started from ("Consulting Services Agreement 1.0").
    pub copied_from: Option<String>,
}

/// (ai) One published version, with the drafts it collapses and what it changed since the version before.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicationDto {
    /// (ai) The published version itself, so the agreement can be rolled back to it.
    pub version_id: Uuid,
    pub number: String,
    pub previous: Option<String>,
    pub collapses_from: Option<String>,
    pub collapses_to: Option<String>,
    pub collapsed_count: i32,
    pub published_by: Option<String>,
    pub published_at: laravel::time::Timestamp,
    pub content_hash: String,
    pub changes: Vec<NetChangeDto>,
    /// (ai) A major version (x.0): the start of a new round of terms, as the publisher chose.
    pub major: bool,
    /// (ai) The publisher's note on what changed and why.
    pub note: Option<String>,
}

/// (ai) An agreement against the one it was copied from: what has changed since the copy, newest draft included.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SourceComparisonDto {
    pub source_id: Uuid,
    pub source_title: String,
    pub source_version: String,
    /// (ai) This agreement's newest version, published or not.
    pub version: String,
    pub changes: Vec<NetChangeDto>,
}

/// (ai) A whole agreement marked up against the one it was copied from, to print or send.
#[derive(Clone, Debug, PartialEq)]
pub struct RedlineDto {
    pub title: String,
    pub version: String,
    /// (ai) Whether the marked-up version is published; a draft says so.
    pub published: bool,
    pub at: laravel::time::Timestamp,
    pub source_title: String,
    pub source_version: String,
    pub sections: Vec<redline::MarkedSectionDto>,
}

/// (ai) A published version's note, for whoever reads what changed since they last looked.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VersionNoteDto {
    pub version: String,
    pub note: String,
}

/// (ai) Everything that changed from one published version to the newest, in one list.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ComparisonDto {
    pub from: String,
    pub to: String,
    pub changes: Vec<NetChangeDto>,
}

/// (ai) What publishing would do right now: how many drafts it collapses and their net change.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PendingDto {
    pub drafts: usize,
    pub since: Option<String>,
    pub latest_draft: String,
    pub changes: Vec<NetChangeDto>,
}

/// (ai) An agreement's publishing page: what is waiting, and every published version, newest first.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicationsDto {
    pub id: Uuid,
    pub title: String,
    pub pending: Option<PendingDto>,
    pub published: Vec<PublicationDto>,
    /// (ai) The newest version against an earlier one: the one asked for, or by default the last major version when
    /// it is two or more versions back.
    pub comparison: Option<ComparisonDto>,
    /// (ai) The newest version (draft or published) and its hash: what a roll back starts from, and which published
    /// version the agreement already reads as.
    pub current_version_id: Option<Uuid>,
    pub current_content_hash: Option<String>,
}

/// (ai) What the editor opens with.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditorDto {
    pub id: Uuid,
    pub title: String,
    pub version_id: Uuid,
    pub version: String,
    pub content_hash: String,
    pub published: Option<String>,
    /// (ai) Ids of the Changes in the newest published version: removing one leaves "Change N. [Deleted]".
    pub published_changes: Vec<String>,
    pub blocks: Vec<blocks::Block>,
    /// (ai) The numbered sections, for picking what a Change points at and for reading the locked terms.
    pub sections: Vec<SectionDto>,
    pub standard: Option<String>,
    /// (ai) Defined terms that are unused, written in lowercase, or used but never defined (`terms::check`).
    pub term_issues: Vec<terms::TermIssueDto>,
    /// (ai) The terms defined in the agreement's own text, which can be renamed everywhere at once.
    pub defined_terms: Vec<terms::DefinedTermDto>,
}

/// (ai) Why an edit from the editor was not saved.
/// (ai) Who a new draft is by: the person responsible for it, a one-line summary for the section histories, and the
/// AI that proposed it ("claude-code · claude-opus-5-5") when a person accepted an AI suggestion.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuthorshipDto {
    pub author_id: Option<i64>,
    pub summary: Option<String>,
    pub proposed_by: Option<String>,
}

impl AuthorshipDto {
    pub fn person(author_id: i64, summary: &str) -> Self {
        Self {
            author_id: Some(author_id),
            summary: tidy(summary),
            proposed_by: None,
        }
    }

    /// (ai) A change an AI proposed and `author_id` accepted.
    pub fn accepted(author_id: i64, summary: &str, proposed_by: &str) -> Self {
        Self {
            proposed_by: tidy(proposed_by),
            ..Self::person(author_id, summary)
        }
    }
}

fn tidy(text: &str) -> Option<String> {
    Some(text.trim().chars().take(200).collect::<String>()).filter(|text| !text.is_empty())
}

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum EditRefusal {
    #[error("Someone saved a newer version ({0}) since you started. Showing the latest; please redo your change.")]
    Stale(String),
    #[error("That change would not leave a valid agreement: {0}")]
    Invalid(String),
    #[error("The {0} are used exactly as published, so they can't be edited here. Add a Change instead.")]
    Locked(String),
    #[error("This is the record of the original contract, so it can't be edited. Start a new agreement from it.")]
    Original,
}

/// (ai) Why a defined term was not renamed.
#[derive(Debug, thiserror::Error)]
pub enum TermRenameRefusal {
    #[error(transparent)]
    Term(#[from] terms::RenameProblem),
    #[error(transparent)]
    Edit(#[from] EditRefusal),
}

/// (ai) One version in one section's history: what happened to the section, who did it, and how it then read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SectionRevisionDto {
    pub version_id: Uuid,
    pub number: String,
    pub published: bool,
    pub author: Option<String>,
    pub summary: Option<String>,
    /// (ai) The AI that proposed this change, when a person accepted an AI suggestion.
    pub proposed_by: Option<String>,
    pub at: laravel::time::Timestamp,
    pub kinds: Vec<changes::ChangeKind>,
    pub words: Vec<diff::WordChangeDto>,
    /// (ai) The section's stored content at this version (null once removed), for restoring it.
    pub content: Option<Vec<blocks::Span>>,
    pub heading: Option<String>,
    pub reference: Option<String>,
    /// (ai) A run of one person's saves shows as one entry: when the run began, and how many saves it holds (0 for a
    /// published version). `at` and `version_id` are its last save.
    pub started_at: laravel::time::Timestamp,
    pub saves: usize,
}

/// (ai) A document as it reads at one version: numbered sections, the canonical text and its hash.
#[derive(Clone, Debug, Serialize)]
pub struct DocumentViewDto {
    pub id: Uuid,
    pub team_id: Option<Uuid>,
    pub kind: DocumentKind,
    pub title: String,
    pub version_id: Uuid,
    pub version: String,
    pub status: VersionStatus,
    pub sections: Vec<SectionDto>,
    pub canonical_text: String,
    pub content_hash: String,
    /// (ai) The standard terms this agreement is built on ("Common Paper Cloud Service Agreement"), which are
    /// locked; None for an agreement written from scratch.
    pub standard: Option<String>,
}

impl DocumentViewDto {
    pub fn find_section(&self, key: &str) -> Option<&SectionDto> {
        self.compiled().find(key).map(|found| {
            self.sections
                .iter()
                .find(|section| section.id == found.id)
                .expect("(ai) found among own sections")
        })
    }

    pub fn subtree(&self, id: &str) -> Vec<SectionDto> {
        self.compiled().subtree(id).into_iter().cloned().collect()
    }

    fn compiled(&self) -> CompiledDto {
        CompiledDto {
            sections: self.sections.clone(),
            canonical_text: self.canonical_text.clone(),
            content_hash: self.content_hash.clone(),
        }
    }
}

fn versionable(id: Uuid) -> VersionableDto {
    VersionableDto {
        alias: VERSIONABLE_ALIAS,
        id,
    }
}

/// (ai) What someone is typing into one section and hasn't committed: its words, and its heading when the section has
/// one (`heading` is then the whole heading, None when removed). For a Cover Page field, just the value as text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkingEditDto {
    pub content: Vec<blocks::Span>,
    #[serde(default)]
    pub has_heading: bool,
    #[serde(default)]
    pub heading: Option<String>,
}

/// (ai) Someone's uncommitted typing, as the editor gets it back: which section, on which draft, and when.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WorkingCopyDto {
    pub block_id: String,
    /// (ai) How a reader finds the section: "Section 3", "Cover Page: Purpose", "Change 2".
    pub reference: String,
    pub base_version_id: Uuid,
    pub edit: WorkingEditDto,
    /// (ai) The typing as plain text, to copy when it can't be put back (the agreement changed since).
    pub text: String,
    pub saved_at: laravel::time::Timestamp,
}

/// (ai) Another open editor on the same agreement: a teammate's, or this person's own second tab.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditingDto {
    pub tab: Uuid,
    pub name: String,
    pub you: bool,
    /// (ai) The section they have open, if any.
    pub block_id: Option<String>,
}

/// (ai) What was saved since the version an editor tab holds, and by whom.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ElsewhereDto {
    pub version_id: Uuid,
    /// (ai) Everyone else who saved, oldest first.
    pub names: Vec<String>,
    /// (ai) This person saved too, from another tab.
    pub you: bool,
    /// (ai) The text is as it was (it was only published, or a change was undone).
    pub same: bool,
    pub changes: Vec<NetChangeDto>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PresenceDto {
    pub people: Vec<EditingDto>,
    pub elsewhere: Option<ElsewhereDto>,
}

/// (ai) A save that had other edits combined in; `elsewhere` when they weren't already reported.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CombinedDto {
    pub elsewhere: Option<ElsewhereDto>,
}
