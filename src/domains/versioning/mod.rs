//! (ai) Versioning: one store for every versioned thing (documents today; standards, clauses and templates
//! next). A thing is named by a fixed alias, never a Rust type name. Versions are immutable: a change is a
//! new version, resolved at the moment of use and then pinned.

mod models;
pub mod ops;
pub mod status;

use laravel::str::Uuid;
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
}

/// (ai) What a new version records: the thing's own snapshot plus the exact text that is hashed.
#[derive(Clone, Debug)]
pub struct NewVersionDto {
    pub snapshot: serde_json::Value,
    pub canonical_text: String,
    pub content_hash: String,
}
