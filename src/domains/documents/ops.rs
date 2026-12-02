use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;

use super::blocks::{self, Block};
use super::models::Document;
use super::{DocumentKind, DocumentViewDto, status, versionable};
use crate::domains::versioning::{self, NewVersionDto, VersionBump};
use crate::models::User;

pub async fn create(
    creator: &User,
    team_id: Uuid,
    kind: DocumentKind,
    title: &str,
    blocks: Vec<Block>,
) -> laravel::Result<DocumentViewDto> {
    let new_version = compile_for_saving(&blocks)?;

    db::transaction(async |_| {
        let document = create!(Document {
            user_id: creator.id,
            team_id,
            kind,
            title,
        })
        .await?;
        let version = versioning::ops::save_draft(versionable(document.id), VersionBump::Build, new_version).await?;

        status::view(document, version)
    })
    .await
}

/// (ai) Saves edited blocks as the document's next draft. None when the document is missing or another team's.
pub async fn revise(
    team_id: Uuid,
    id: Uuid,
    bump: VersionBump,
    blocks: Vec<Block>,
) -> laravel::Result<Option<DocumentViewDto>> {
    let new_version = compile_for_saving(&blocks)?;
    let Some(document) = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?
    else {
        return Ok(None);
    };

    let version = versioning::ops::save_draft(versionable(document.id), bump, new_version).await?;

    Ok(Some(status::view(document, version)?))
}

fn compile_for_saving(blocks: &[Block]) -> laravel::Result<NewVersionDto> {
    let compiled = blocks::compile(blocks).map_err(|problems| laravel::Error::new(422, problems))?;

    Ok(NewVersionDto {
        snapshot: serde_json::to_value(blocks)?,
        canonical_text: compiled.canonical_text,
        content_hash: compiled.content_hash,
    })
}
