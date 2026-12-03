//! (ai) Templates: open-source standard agreements people start from, so a new account can begin drafting without
//! being invited anywhere. Each template is a block tree converted from its published source (see
//! `database/templates/convert_common_paper.py`) and compiled into the app; starting from one creates an ordinary
//! agreement in the person's current team, with the source and licence credited in its text and first version.

pub mod pages;
pub mod status;

use serde::{Deserialize, Serialize};

use crate::domains::documents::blocks::{Block, SectionDto};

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
    blocks: Vec<Block>,
}
