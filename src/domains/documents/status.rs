use laravel::str::Uuid;

use super::blocks::{self, Block};
use super::changes;
use super::models::Document;
use super::{DocumentSummaryDto, DocumentViewDto, PendingDto, PublicationDto, PublicationsDto, versionable};
use crate::domains::versioning::{self, PublishedDto, VersionDto};
use crate::models::User;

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
        let published = versioning::status::latest_published(versionable(document.id)).await?;
        summaries.push(DocumentSummaryDto {
            id: document.id,
            team_id: document.team_id,
            kind: document.kind,
            title: document.title,
            version: version.number,
            content_hash: version.content_hash,
            published: published.map(|version| short(&version.number)),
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

/// (ai) The publishing page for one of the team's documents: pending drafts and every published version.
pub async fn publications(team_id: Uuid, id: Uuid) -> laravel::Result<Option<PublicationsDto>> {
    let Some(document) = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let thing = versionable(document.id);

    let mut published = Vec::new();
    for entry in versioning::status::published_history(thing).await? {
        published.push(publication(entry).await?);
    }

    let (drafts, changed) = versioning::status::unpublished(thing).await?;
    let pending = match versioning::status::latest(thing).await? {
        Some(latest) if drafts > 0 && changed => {
            let previous = versioning::status::latest_published(thing).await?;
            Some(PendingDto {
                drafts,
                since: previous.as_ref().map(|version| short(&version.number)),
                latest_draft: latest.number.clone(),
                changes: changes::between(&blocks_of(previous.as_ref())?, &blocks_of(Some(&latest))?),
            })
        }
        _ => None,
    };

    Ok(Some(PublicationsDto {
        id: document.id,
        title: document.title,
        pending,
        published,
    }))
}

pub(super) async fn publication(entry: PublishedDto) -> laravel::Result<PublicationDto> {
    let published_by = match entry.published_by {
        Some(id) => User::find(id).await?.map(|user| user.name),
        None => None,
    };

    Ok(PublicationDto {
        changes: changes::between(&blocks_of(entry.previous.as_ref())?, &blocks_of(Some(&entry.version))?),
        number: short(&entry.version.number),
        previous: entry.previous.as_ref().map(|version| short(&version.number)),
        collapses_from: entry.collapses_from,
        collapses_to: entry.collapses_to,
        collapsed_count: entry.collapsed_count,
        published_by,
        published_at: entry.version.created_at,
        content_hash: entry.version.content_hash,
    })
}

fn blocks_of(version: Option<&VersionDto>) -> laravel::Result<Vec<Block>> {
    match version {
        Some(version) => Ok(serde_json::from_value(version.snapshot.clone())?),
        None => Ok(Vec::new()),
    }
}

/// (ai) Published versions read as "1.0", "1.1", "2.0"; drafts keep all three parts.
fn short(number: &str) -> String {
    number.strip_suffix(".0").unwrap_or(number).to_string()
}
