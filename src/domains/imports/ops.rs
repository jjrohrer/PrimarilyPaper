use laravel::model::create;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::convert::{self, ConvertError};
use super::models::Original;
use crate::domains::documents::blocks::{BlockKind, Span};
use crate::domains::documents::{self, DocumentKind};
use crate::domains::hashing;
use crate::domains::versioning::PublishBump;
use crate::models::User;

/// (ai) Imports an old contract: converts the file into a new agreement (filed under `engagement` when given) and
/// keeps the file itself, byte for byte, as its original. `name` (the list label) defaults to the contract's own title
/// line. Returns
/// the new agreement's id, or why the file couldn't be converted.
pub async fn import(
    uploader: &User,
    team_id: Uuid,
    file_name: &str,
    bytes: Vec<u8>,
    name: Option<&str>,
    engagement: Option<Uuid>,
) -> laravel::Result<Result<Uuid, ConvertError>> {
    let converted = match convert::convert(&bytes) {
        Ok(converted) => converted,
        Err(problem) => return Ok(Err(problem)),
    };
    let file_name = clean_file_name(file_name, converted.format);
    let name = name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .or(converted.title.clone())
        .unwrap_or_else(|| stem(&file_name));
    let mut blocks = converted.blocks;
    // (ai) The name labels the agreement in lists; the contract keeps its own title line. Only a file with no title
    // line takes the name as one.
    if converted.title.is_none()
        && let Some(title) = blocks.iter_mut().find(|block| block.kind == BlockKind::Title)
    {
        title.content = vec![Span::Text { text: name.clone() }];
    }
    let summary = format!("Converted from the original {} “{file_name}”", converted.format.words());

    let agreement = documents::ops::create_with_summary(
        uploader,
        team_id,
        DocumentKind::Agreement,
        &name,
        blocks,
        &summary,
        None,
    )
    .await?;
    if engagement.is_some() {
        documents::ops::set_engagement(team_id, agreement.id, engagement).await?;
    }
    create!(Original {
        team_id,
        document_id: agreement.id,
        file_name,
        format: converted.format.content_type(),
        size: bytes.len() as i64,
        sha256: hashing::sha256_bytes(&bytes),
        contents: bytes,
        uploaded_by: uploader.id,
    })
    .await?;

    Ok(Ok(agreement.id))
}

/// (ai) Records that someone checked the converted agreement against its original, and publishes it: 1.0, or the next
/// minor version after a correction. It is then the record of the old contract and can't be edited (`reopen` undoes
/// that). Returns the published version's number; None when the agreement has no original or isn't the team's.
pub async fn mark_checked(team_id: Uuid, document_id: Uuid, checker: &User) -> laravel::Result<Option<String>> {
    let Some(original) = Original::query()
        .filter(Original::document_id.eq(document_id))
        .filter(Original::team_id.eq(team_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    if original.checked_at.is_none() {
        let note = format!(
            "The original contract, converted from “{}” and checked against it.",
            original.file_name
        );
        let bump = match documents::status::published_in_team(team_id, document_id).await? {
            Some(_) => PublishBump::Minor,
            None => PublishBump::Major,
        };
        // (ai) "Nothing to publish" just means the newest version is already the checked text.
        documents::ops::publish_with_note(team_id, document_id, bump, checker, Some(note)).await?;
        Original::query()
            .filter(Original::id.eq(original.id))
            .update()
            .checked_at(Some(laravel::now()))
            .checked_by(Some(checker.id))
            .await?;
    }

    let published = documents::status::published_in_team(team_id, document_id).await?;

    Ok(Some(published.map(|view| view.version).unwrap_or_default()))
}

/// (ai) Opens a checked conversion for correction: it can be edited again and needs checking again. Versions already
/// published stay as they are. False when the agreement has no original or isn't the team's.
pub async fn reopen(team_id: Uuid, document_id: Uuid) -> laravel::Result<bool> {
    let reopened = Original::query()
        .filter(Original::document_id.eq(document_id))
        .filter(Original::team_id.eq(team_id))
        .update()
        .checked_at(None::<Timestamp>)
        .checked_by(None::<i64>)
        .await?;

    Ok(reopened > 0)
}

/// (ai) The uploaded name, for showing and downloading only: path parts and odd characters removed, the extension
/// matching what the file really is.
fn clean_file_name(name: &str, format: convert::Format) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " .-_()".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let stem = stem(cleaned.trim());
    let stem = if stem.is_empty() { "original".to_string() } else { stem };
    let extension = match format {
        convert::Format::Word => "docx",
        convert::Format::Pdf => "pdf",
    };
    format!("{}.{extension}", stem.chars().take(120).collect::<String>())
}

fn stem(name: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem.to_string(),
        _ => name.to_string(),
    }
}
