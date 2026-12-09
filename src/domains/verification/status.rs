use laravel::str::Uuid;
use laravel::url;

use super::models::IssuedPdf;
use super::{IssuedPdfDto, MatchDto, PrintoutDto, SignedPrintDto, VerifyDto};
use crate::domains::documents::{self, DocumentViewDto};
use crate::domains::signing::{SignedFile, SignerKey};
use crate::domains::versioning::VersionStatus;
use crate::domains::{hashing, signing, teams, templates};
use crate::models::User;

/// (ai) Whether a PDF file is byte for byte one the app issued. It says only which version and whether signed, never
/// the agreement's name: the person asking already holds the file.
pub async fn issued(sha256: &str) -> laravel::Result<IssuedPdfDto> {
    let found = IssuedPdf::first_where(IssuedPdf::sha256.eq(sha256.trim().to_lowercase())).await?;
    Ok(match found {
        Some(pdf) => IssuedPdfDto {
            issued: true,
            version: Some(pdf.version),
            content_hash: Some(pdf.content_hash),
            signed: pdf.signed,
            record_number: pdf.record_number,
            issued_at: Some(pdf.created_at),
        },
        None => IssuedPdfDto {
            issued: false,
            version: None,
            content_hash: None,
            signed: false,
            record_number: None,
            issued_at: None,
        },
    })
}

/// (ai) What the public verify page says about a hash: which published versions it is, and their signatures.
pub async fn verify(hash: &str, viewer: Option<&User>) -> laravel::Result<VerifyDto> {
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
    for (document_id, title, version, version_id, published_at) in documents::status::published_with_hash(&hash).await?
    {
        let party = match viewer {
            Some(viewer) => {
                let member = match documents::status::team_of_document(document_id).await? {
                    Some(team) => teams::status::role_in(viewer, team).await?.is_some(),
                    None => false,
                };
                member || signing::status::asked_to_sign(version_id, &viewer.email).await?
            }
            None => false,
        };
        matches.push(MatchDto {
            title: party.then_some(title),
            version,
            published_at: party.then_some(published_at),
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
    let text_name = text_name(&view.title, &short(&view.version));
    let layout = Layout {
        pdf_url: format!("/agreements/{document_id}/versions/{version_id}/pdf"),
        text_url: format!("/agreements/{document_id}/versions/{version_id}/text"),
        text_name,
        back_url: format!("/agreements/{document_id}/versions"),
        back_label: "Versions".to_string(),
        signed: None,
    };

    Ok(Some(lay_out(view, layout).await?))
}

/// (ai) A signed copy for the sender's team, ready to print with its signatures; None until everyone has signed.
pub async fn signed_printout(
    team_id: Uuid,
    document_id: Uuid,
    request_id: Uuid,
) -> laravel::Result<Option<PrintoutDto>> {
    let Some(copy) = signing::status::copy(team_id, document_id, request_id).await? else {
        return Ok(None);
    };
    let (Some(files), Some(completed_at)) = (copy.files, copy.completed_at) else {
        return Ok(None);
    };
    let Some(view) = documents::status::view_at(document_id, copy.version_id).await? else {
        return Ok(None);
    };
    let layout = Layout {
        pdf_url: format!("/agreements/{document_id}/signatures/{request_id}/pdf"),
        text_url: files.text_url,
        text_name: files.text_name,
        back_url: format!("/agreements/{document_id}/signatures/{request_id}"),
        back_label: "Signed copy".to_string(),
        signed: Some(SignedPrintDto {
            signers: copy.signers,
            completed_at,
            record_number: copy.record_number,
            record_hash: copy.record_hash,
            seals: copy.seals,
            record_file: signing::status::team_file(team_id, document_id, request_id, SignedFile::Record).await?,
        }),
    };

    Ok(Some(lay_out(view, layout).await?))
}

/// (ai) A signed copy for one of its signers (through their link or their account), with its signatures; None until
/// everyone has signed, or when the signer can't be reached that way.
pub async fn signer_printout(key: SignerKey<'_>) -> laravel::Result<Option<PrintoutDto>> {
    let Some(signer) = signing::status::for_signer(key).await? else {
        return Ok(None);
    };
    let (Some(files), Some(completed_at)) = (signer.files, signer.completed_at) else {
        return Ok(None);
    };
    let Some(view) = documents::status::view_at(signer.document_id, signer.version_id).await? else {
        return Ok(None);
    };
    let layout = Layout {
        pdf_url: format!("{}/pdf", signer.action),
        text_url: files.text_url,
        text_name: files.text_name,
        back_url: signer.action,
        back_label: "Back".to_string(),
        signed: Some(SignedPrintDto {
            signers: signer.signers,
            completed_at,
            record_number: signer.record_number,
            record_hash: signer.record_hash,
            seals: signer.seals,
            record_file: signing::status::signer_file(key, SignedFile::Record).await?,
        }),
    };

    Ok(Some(lay_out(view, layout).await?))
}

/// (ai) What differs between printouts: where the text downloads from, where "back" goes, and any signatures.
struct Layout {
    pdf_url: String,
    text_url: String,
    text_name: String,
    back_url: String,
    back_label: String,
    signed: Option<SignedPrintDto>,
}

async fn lay_out(view: DocumentViewDto, layout: Layout) -> laravel::Result<PrintoutDto> {
    let published_at = documents::status::version_of(view.id, view.version_id)
        .await?
        .map(|version| version.created_at)
        .ok_or_else(|| laravel::Error::msg("(ai) a viewed version exists"))?;
    let verify_url = url::to(&format!("/verify/{}", view.content_hash));

    Ok(PrintoutDto {
        qr: hashing::qr_svg(&verify_url),
        signatures: signing::status::completed_for_version(view.version_id).await?,
        fingerprint: hashing::fingerprint(&view.content_hash),
        document_id: view.id,
        version: short(&view.version),
        title: view.title,
        published_at,
        sections: view.sections,
        verify_url,
        standard_check: templates::status::check_standard(view.standard.as_deref(), &view.canonical_text)?,
        canonical_text: view.canonical_text,
        pdf_url: layout.pdf_url,
        text_url: layout.text_url,
        text_name: layout.text_name,
        back_url: layout.back_url,
        back_label: layout.back_label,
        signed: layout.signed,
    })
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
