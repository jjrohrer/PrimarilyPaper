use laravel::str::Uuid;
use laravel::url;

use super::{MatchDto, PrintoutDto, VerifyDto};
use crate::domains::documents::{self, DocumentViewDto};
use crate::domains::versioning::VersionStatus;
use crate::domains::{hashing, signing};

/// (ai) What the public verify page says about a hash: which published versions it is, and their signatures.
pub async fn verify(hash: &str) -> laravel::Result<VerifyDto> {
    let hash = hash.trim().to_lowercase();
    let well_formed = hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit());
    if !well_formed {
        return Ok(VerifyDto {
            hash,
            well_formed,
            fingerprint: None,
            matches: Vec::new(),
        });
    }

    let mut matches = Vec::new();
    for (_, title, version, version_id, published_at) in documents::status::published_with_hash(&hash).await? {
        matches.push(MatchDto {
            title,
            version,
            published_at,
            signatures: signing::status::completed_for_version(version_id).await?,
        });
    }

    Ok(VerifyDto {
        fingerprint: Some(hashing::fingerprint(&hash)),
        hash,
        well_formed,
        matches,
    })
}

/// (ai) One of the team's published versions, ready to print; None for a draft, another team's agreement, or a
/// version that isn't this agreement's.
pub async fn printout(team_id: Uuid, document_id: Uuid, version_id: Uuid) -> laravel::Result<Option<PrintoutDto>> {
    let Some(view) = published_view(team_id, document_id, version_id).await? else {
        return Ok(None);
    };
    let published_at = documents::status::version_of(document_id, version_id)
        .await?
        .map(|version| version.created_at)
        .ok_or_else(|| laravel::Error::msg("(ai) a viewed version exists"))?;
    let verify_url = url::to(&format!("/verify/{}", view.content_hash));
    let version = short(&view.version);

    Ok(Some(PrintoutDto {
        qr: hashing::qr_svg(&verify_url),
        text_url: format!("/agreements/{document_id}/versions/{version_id}/text"),
        text_name: text_name(&view.title, &version),
        signatures: signing::status::completed_for_version(version_id).await?,
        fingerprint: hashing::fingerprint(&view.content_hash),
        document_id,
        title: view.title,
        version,
        published_at,
        sections: view.sections,
        verify_url,
    }))
}

/// (ai) The exact canonical text of one of the team's published versions, as (file name, text): what is hashed.
pub async fn text(team_id: Uuid, document_id: Uuid, version_id: Uuid) -> laravel::Result<Option<(String, String)>> {
    Ok(published_view(team_id, document_id, version_id)
        .await?
        .map(|view| (text_name(&view.title, &short(&view.version)), view.canonical_text)))
}

async fn published_view(
    team_id: Uuid,
    document_id: Uuid,
    version_id: Uuid,
) -> laravel::Result<Option<DocumentViewDto>> {
    if documents::status::team_of_document(document_id).await? != Some(team_id) {
        return Ok(None);
    }
    Ok(documents::status::view_at(document_id, version_id)
        .await?
        .filter(|view| view.status == VersionStatus::Published))
}

fn short(number: &str) -> String {
    number.strip_suffix(".0").unwrap_or(number).to_string()
}

/// (ai) "Acme NDA, version 1.1.txt" with anything awkward in a file name replaced.
fn text_name(title: &str, version: &str) -> String {
    let safe: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '.' | ',' | '–' | '(' | ')') {
                c
            } else {
                '-'
            }
        })
        .collect();
    format!("{}, version {version}.txt", safe.trim())
}
