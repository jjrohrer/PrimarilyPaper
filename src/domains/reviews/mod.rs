//! (ai) Reviews: what an AI (or a person) said about one exact version of a document. A review records the
//! hash it read, so a review of 0.1.0 never silently carries over to 0.1.1. Reviews from different models
//! line up clause by clause.

mod models;
pub mod ops;
pub mod pages;
pub mod status;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Concern,
    Blocker,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FindingDto {
    pub section_id: String,
    pub severity: Severity,
    pub comment: String,
}

/// (ai) A finding as a reviewer sends it: `section` may be a block id, "2.1" or "Section 2.1".
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct IncomingFindingDto {
    pub section: String,
    pub severity: Severity,
    pub comment: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct NewReviewDto {
    pub reviewer: String,
    pub client: String,
    pub reviewed_hash: String,
    pub summary: String,
    pub findings: Vec<IncomingFindingDto>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReviewDto {
    pub id: Uuid,
    pub version_id: Uuid,
    pub reviewer: String,
    pub client: String,
    pub reviewed_hash: String,
    pub summary: String,
    pub findings: Vec<FindingDto>,
    pub created_at: Timestamp,
}

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum ReviewRefusal {
    #[error(
        "The agreement changed since you read it: you reviewed {reviewed}, the current version's hash is {current}. Read it again and review the current version."
    )]
    StaleHash { reviewed: String, current: String },
    #[error("There is no section `{0}` in this agreement.")]
    UnknownSection(String),
    #[error("A review needs a summary.")]
    MissingSummary,
}
