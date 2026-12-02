//! (ai) Documents: agreements, standards and reusable clauses, each a tree of blocks. Content is stored
//! only as versions in the versioning domain; this domain owns the document record and the block compiler.

pub mod blocks;
pub mod diff;
pub mod edits;
mod models;
pub mod ops;
pub mod pages;
pub mod status;

use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::domains::versioning::{VersionStatus, VersionableDto};
use blocks::{CompiledDto, SectionDto};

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
