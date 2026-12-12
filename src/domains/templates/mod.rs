//! (ai) Templates: open-source standard agreements people start from, so a new account can begin drafting without
//! being invited anywhere. Each template is a block tree converted from its published source (see
//! `database/templates/convert_common_paper.py`) and compiled into the app; starting from one creates an ordinary
//! agreement in the person's current team, with the source and licence credited in its text and first version.

pub mod pages;
pub mod status;

use serde::{Deserialize, Serialize};

use crate::domains::documents::blocks::{Block, SectionDto};

/// (ai) The `source_commit` of a template whose source isn't on GitHub yet: converted from the publisher's Google Doc
/// and waiting to move to a fork of their text there.
pub const PENDING_SOURCE: &str = "pending";

/// (ai) A template as listed: what it is for, who published it and under which licence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TemplateSummaryDto {
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub category: String,
    pub publisher: String,
    pub source_url: String,
    pub license: String,
    pub license_url: String,
    pub clauses: usize,
    /// (ai) The upstream file it was converted from, at a fixed commit, with that file's SHA-256.
    pub source_file: String,
    pub source_commit: String,
    pub source_file_sha256: String,
    /// (ai) Its source isn't pinned on GitHub yet (`PENDING_SOURCE`).
    pub source_pending: bool,
    /// (ai) SHA-256 of its Standard Terms block as it reads in an agreement (`blocks::standard_terms`).
    pub standard_sha256: String,
    /// (ai) The same, for earlier conversions of the same source before a converter fix: agreements made from them
    /// still carry the standard as we offered it.
    pub earlier_standard_sha256: Vec<String>,
}

/// (ai) How an agreement's Standard Terms compare with the published standard it names.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StandardCheckDto {
    /// (ai) "Common Paper Mutual Non-Disclosure Agreement".
    pub name: String,
    /// (ai) The template's published Standard Terms fingerprint.
    pub expected: String,
    /// (ai) This agreement's, cut from its signed text; None when no Standard Terms block could be found.
    pub actual: Option<String>,
    pub matches: bool,
    pub source_url: String,
    pub source_file: String,
    pub source_commit: String,
}

/// (ai) A template with its text, compiled as the agreement would read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TemplatePreviewDto {
    pub template: TemplateSummaryDto,
    pub sections: Vec<SectionDto>,
}

#[derive(Deserialize)]
struct TemplateFile {
    slug: String,
    title: String,
    summary: String,
    category: String,
    publisher: String,
    source_url: String,
    license: String,
    license_url: String,
    source_file: String,
    source_commit: String,
    source_file_sha256: String,
    /// (ai) Standard Terms fingerprints of earlier conversions of the same source, before a converter fix.
    #[serde(default)]
    earlier_standard_sha256: Vec<String>,
    blocks: Vec<Block>,
}
