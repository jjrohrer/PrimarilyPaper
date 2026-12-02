use laravel::str::Uuid;

use super::blocks::{self, Block};
use super::models::Document;
use super::{DocumentSummaryDto, DocumentViewDto, versionable};
use crate::domains::versioning::{self, VersionDto};

pub async fn list_for_team(team_id: Uuid) -> laravel::Result<Vec<DocumentSummaryDto>> {
    let documents = Document::query()
        .filter(Document::team_id.eq(team_id))
        .order_by(Document::created_at.desc())
        .get()
        .await?;

    let mut summaries = Vec::with_capacity(documents.len());
    for document in documents {
        let Some(version) = versioning::status::latest(versionable(document.id)).await? else {
            continue;
        };
        summaries.push(DocumentSummaryDto {
            id: document.id,
            team_id: document.team_id,
            kind: document.kind,
            title: document.title,
            version: version.number,
            content_hash: version.content_hash,
        });
    }

    Ok(summaries)
}

/// (ai) The newest version of one of the team's documents; None when it is missing or another team's.
pub async fn current_in_team(team_id: Uuid, id: Uuid) -> laravel::Result<Option<DocumentViewDto>> {
    let document = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?;

    match document {
        Some(document) => view_of_latest(document).await,
        None => Ok(None),
    }
}

pub(super) async fn view_of_latest(document: Document) -> laravel::Result<Option<DocumentViewDto>> {
    match versioning::status::latest(versionable(document.id)).await? {
        Some(version) => Ok(Some(view(document, version)?)),
        None => Ok(None),
    }
}

pub(super) fn view(document: Document, version: VersionDto) -> laravel::Result<DocumentViewDto> {
    let blocks: Vec<Block> = serde_json::from_value(version.snapshot)?;
    let compiled = blocks::compile(&blocks)?;

    if compiled.content_hash != version.content_hash {
        return Err(laravel::Error::msg(
            "(ai) stored version no longer compiles to its recorded hash",
        ));
    }

    Ok(DocumentViewDto {
        id: document.id,
        team_id: document.team_id,
        kind: document.kind,
        title: document.title,
        version_id: version.id,
        version: version.number,
        status: version.status,
        sections: compiled.sections,
        canonical_text: compiled.canonical_text,
        content_hash: compiled.content_hash,
    })
}

/// (ai) The block tree saved in one version, for editing and for applying suggested edits.
pub async fn blocks_at(version_id: Uuid) -> laravel::Result<Option<Vec<Block>>> {
    match versioning::status::find(version_id).await? {
        Some(version) => Ok(Some(serde_json::from_value(version.snapshot)?)),
        None => Ok(None),
    }
}

/// (ai) Which team owns a document, so a page can check membership before showing it.
pub async fn team_of_document(id: Uuid) -> laravel::Result<Option<Uuid>> {
    Ok(Document::find(id).await?.and_then(|document| document.team_id))
}
