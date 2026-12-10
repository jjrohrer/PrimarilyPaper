//! (ai) Versioning: one store for every versioned thing (documents today; standards, clauses and templates
//! next). A thing is named by a fixed alias, never a Rust type name. Versions are immutable: a change is a
//! new version, resolved at the moment of use and then pinned.
//!
//! Drafts are working versions (0.1.0, 0.1.1, … or 1.0.1, 1.0.2, …): authors may make hundreds. Publishing
//! collapses every draft since the last published version into one published version (1.0.0, 1.1.0, 2.0.0) that
//! readers see, recording which drafts it collapses. Drafts that net out to no change publish nothing.

mod models;
pub mod ops;
pub mod status;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::prelude::Enum)]
#[serde(rename_all = "snake_case")]
pub enum VersionStatus {
    Draft,
    Published,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionBump {
    Build,
    Minor,
    Major,
}

/// (ai) What a version belongs to: a fixed alias such as `document`, plus the thing's id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VersionableDto {
    pub alias: &'static str,
    pub id: Uuid,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VersionDto {
    pub id: Uuid,
    pub number: String,
    pub status: VersionStatus,
    pub snapshot: serde_json::Value,
    pub canonical_text: String,
    pub content_hash: String,
    pub created_at: Timestamp,
    /// (ai) Who made it (for a published version, who published it), when known.
    pub author_id: Option<i64>,
    pub summary: Option<String>,
    /// (ai) The AI that proposed the change, when a person accepted an AI suggestion.
    pub proposed_by: Option<String>,
    /// (ai) On a published version: the publisher's note on what changed and why. Not part of the hashed text.
    pub note: Option<String>,
}

/// (ai) How big a published change is: minor (1.0 → 1.1) or major (1.1 → 2.0). The first publish is always 1.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::prelude::Enum)]
#[serde(rename_all = "snake_case")]
pub enum PublishBump {
    Minor,
    Major,
}

/// (ai) One published version and the drafts it stands for.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublishedDto {
    pub version: VersionDto,
    pub previous: Option<VersionDto>,
    pub collapses_from: Option<String>,
    pub collapses_to: Option<String>,
    pub collapsed_count: i32,
    pub published_by: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum PublishRefusal {
    #[error("Nothing to publish: there are no drafts since version {0}.")]
    NoDrafts(String),
    #[error("Nothing to publish: the drafts since version {0} add up to no change.")]
    NoNetChange(String),
    #[error("Nothing to publish yet.")]
    Empty,
}

/// (ai) What a new version records: the thing's own snapshot plus the exact text that is hashed.
#[derive(Clone, Debug)]
pub struct NewVersionDto {
    pub snapshot: serde_json::Value,
    pub canonical_text: String,
    pub content_hash: String,
    pub author_id: Option<i64>,
    pub summary: Option<String>,
    pub proposed_by: Option<String>,
}
