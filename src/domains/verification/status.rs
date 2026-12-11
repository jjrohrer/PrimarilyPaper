use laravel::str::Uuid;
use laravel::url;

use super::models::IssuedPdf;
use super::{DiagnosisDto, IssuedPdfDto, MatchDto, PrintoutDto, SignedPrintDto, Verdict, VerifyDto};
use crate::domains::documents::{self, DocumentViewDto, blocks};
use crate::domains::signing::{SignedFile, SignerKey};
use crate::domains::versioning::VersionStatus;
use crate::domains::{counterparty, hashing, signing, teams, templates};
use crate::models::User;

/// (ai) The fingerprints of a copy's parts, as the browser or check_pdf.py computed them from its text
/// (`blocks::TextParts::hash`), with its title and the whole text's fingerprint.
pub struct CopyParts<'a> {
    pub title: &'a str,
    pub full: &'a str,
    /// (ai) SHA-256 of the whole text with its whitespace collapsed (`collapse`), or "".
    pub words: &'a str,
    /// (ai) When there's no title line: the collapsed text's opening (up to 200 characters), to find candidates.
    pub head: &'a str,
    pub cover: &'a str,
    pub changes: &'a str,
    pub terms: &'a str,
    pub credit: &'a str,
}

/// (ai) Finds the published version a copy is closest to (by title, then by how many parts match) and says what it is.
/// The text itself never comes to us: only the title and the fingerprints.
struct Candidate {
    score: usize,
    exact: bool,
    signed: bool,
    document_id: Uuid,
    number: String,
    version_id: Uuid,
    text: String,
    differs: Vec<String>,
}

impl Candidate {
    /// (ai) The closer copy wins: an exact match, then more matching parts, then the signed version (a copy is usually
    /// made from what was signed), then the newest (candidates come newest first, so a tie keeps the earlier one).
    fn beats(&self, other: &Candidate) -> bool {
        (self.exact, self.score, self.signed) > (other.exact, other.score, other.signed)
    }
}

/// (ai) Whether this person is a party to the agreement: on its team, or asked to sign any version of it.
async fn party_to(viewer: &User, document_id: Uuid) -> laravel::Result<bool> {
    if let Some(team) = documents::status::team_of_document(document_id).await?
        && teams::status::role_in(viewer, team).await?.is_some()
    {
        return Ok(true);
    }
    Ok(signing::status::signer_on_document(document_id, &viewer.email)
        .await?
        .is_some())
}

/// (ai) Finds the published version a copy is closest to and says what it is. The text itself never comes to us: only
/// the title and the fingerprints. Look-alikes are the danger (anyone can publish an agreement with the same title
/// and nearly the same words, and have friends sign it), so a party is compared with THEIR agreement, and an exact
/// match says who signed it and how many agreements share the title.
pub async fn diagnose(copy: CopyParts<'_>, viewer: Option<&User>) -> laravel::Result<DiagnosisDto> {
    let mut candidates = Vec::new();
    let mut signed_versions = std::collections::HashMap::new();
    // (ai) Text copied out of a PDF viewer has lost its line breaks, so its title can't be cut off; then the opening
    // words find the candidates, and the whole text with its spacing collapsed (`words`) must match one exactly.
    let found = if copy.title.is_empty() && copy.head.split_whitespace().count() >= 3 {
        let first: Vec<&str> = copy.head.split_whitespace().take(2).collect();
        documents::status::published_starting(&format!("{} {}", first[0], first[1]))
            .await?
            .into_iter()
            .filter(|(.., text)| collapse(text).starts_with(copy.head))
            .collect()
    } else {
        documents::status::published_titled(copy.title).await?
    };
    for (document_id, number, version_id, text) in found {
        if let std::collections::hash_map::Entry::Vacant(slot) = signed_versions.entry(document_id) {
            slot.insert(signing::status::signed_version(document_id).await?);
        }
        let parts = blocks::parts(&text);
        let exact = hashing::sha256(&text) == copy.full
            || (!copy.words.is_empty() && hashing::sha256(&collapse(&text)) == copy.words);
        let mut differs = Vec::new();
        for (name, theirs, ours) in [
            ("cover", &parts.cover, copy.cover),
            ("changes", &parts.changes, copy.changes),
            ("terms", &parts.terms, copy.terms),
            ("credit", &parts.credit, copy.credit),
        ] {
            if blocks::TextParts::hash(theirs) != ours {
                differs.push(name.to_string());
            }
        }
        // (ai) Every part word for word, and only the blank lines around them differ (a pasted copy without its last
        // newline): the same words, so the same agreement.
        let exact = exact || differs.is_empty();
        candidates.push(Candidate {
            score: 4 - differs.len(),
            exact,
            signed: signed_versions[&document_id].as_deref() == Some(number.as_str()),
            document_id,
            number,
            version_id,
            text,
            differs,
        });
    }
    let agreements = signed_versions.len();

    let mut own = Vec::new();
    if let Some(viewer) = viewer {
        for document_id in signed_versions.keys() {
            if party_to(viewer, *document_id).await? {
                own.push(*document_id);
            }
        }
    }
    // (ai) A party is compared with their own agreement; an exact copy of somebody else's is a look-alike.
    let reference = if own.is_empty() {
        best_of(candidates.iter())
    } else {
        best_of(candidates.iter().filter(|each| own.contains(&each.document_id)))
    };
    let lookalike = !own.is_empty()
        && !reference.is_some_and(|reference| reference.exact)
        && candidates
            .iter()
            .any(|each| each.exact && !own.contains(&each.document_id));

    let Some(reference) = reference.filter(|best| best.exact || best.score > 0) else {
        return Ok(DiagnosisDto::unknown(agreements));
    };
    let signed_version = signed_versions[&reference.document_id].clone();
    let verdict = if !reference.exact {
        Verdict::Altered
    } else if signed_version
        .as_ref()
        .is_some_and(|signed| *signed != reference.number)
    {
        Verdict::GenuineOtherVersion
    } else {
        Verdict::Genuine
    };
    let terms_known_as = if reference.differs.iter().any(|part| part == "terms") {
        templates::status::all()?
            .into_iter()
            .find(|template| {
                template.standard_sha256 == copy.terms
                    || template
                        .earlier_standard_sha256
                        .iter()
                        .any(|earlier| earlier == copy.terms)
            })
            .map(|template| format!("{} {}", template.publisher, template.title))
    } else {
        None
    };
    let party = own.contains(&reference.document_id);
    // (ai) Who signed, masked: enough to tell "these are the people I expect" from throwaway accounts. Only for an
    // exact copy, whose holder already has the names in it.
    let signed_by = if reference.exact {
        signing::status::signers_of_version(reference.version_id).await?
    } else {
        Vec::new()
    };

    Ok(DiagnosisDto {
        verdict,
        matched_version: Some(reference.number.clone()),
        signed_version,
        differs: if reference.exact {
            Vec::new()
        } else {
            reference.differs.clone()
        },
        terms_known_as,
        compare_text: party.then(|| reference.text.clone()),
        agreement_url: party.then(|| format!("/agreements/{}/signatures", reference.document_id)),
        party,
        signed_by,
        agreements_with_title: agreements,
        lookalike,
    })
}

fn best_of<'a>(pool: impl Iterator<Item = &'a Candidate>) -> Option<&'a Candidate> {
    pool.fold(None, |best, each| match best {
        Some(best) if !each.beats(best) => Some(best),
        _ => Some(each),
    })
}

/// (ai) A text with every run of whitespace made one space, as when it's copied out of a PDF viewer.
pub fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// (ai) Whether a PDF file is byte for byte one the app issued. It says only which version and whether signed, never
/// the agreement's name: the person asking already holds the file.
pub async fn issued(sha256: &str, text: Option<&str>) -> laravel::Result<IssuedPdfDto> {
    let found = IssuedPdf::first_where(IssuedPdf::sha256.eq(sha256.trim().to_lowercase())).await?;
    let same_text_issued_at = match (&found, text) {
        (None, Some(text)) => IssuedPdf::query()
            .filter(IssuedPdf::content_hash.eq(text.trim().to_lowercase()))
            .order_by(IssuedPdf::created_at.asc())
            .first()
            .await?
            .map(|pdf| pdf.created_at),
        _ => None,
    };
    Ok(match found {
        Some(pdf) => IssuedPdfDto {
            issued: true,
            version: Some(pdf.version),
            content_hash: Some(pdf.content_hash),
            signed: pdf.signed,
            record_number: pdf.record_number,
            issued_at: Some(pdf.created_at),
            same_text_issued_at: None,
        },
        None => IssuedPdfDto {
            issued: false,
            version: None,
            content_hash: None,
            signed: false,
            record_number: None,
            issued_at: None,
            same_text_issued_at,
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
        pending: Vec::new(),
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
        pending: Vec::new(),
    };

    Ok(Some(lay_out(view, layout).await?))
}

/// (ai) A signed copy for one of its signers (through their link or their account), with its signatures; None until
/// everyone has signed, or when the signer can't be reached that way.
pub async fn signer_printout(key: SignerKey<'_>) -> laravel::Result<Option<PrintoutDto>> {
    let Some(signer) = signing::status::for_signer(key).await? else {
        return Ok(None);
    };
    let Some(view) = documents::status::view_at(signer.document_id, signer.version_id).await? else {
        return Ok(None);
    };
    // (ai) Before everyone has signed: the text to sign, printable and as a PDF, without signatures.
    let (Some(files), Some(completed_at)) = (signer.files, signer.completed_at) else {
        let Some((text_name, _)) = signing::status::signer_file(key, SignedFile::Text).await? else {
            return Ok(None);
        };
        let layout = Layout {
            pdf_url: format!("{}/pdf", signer.action),
            text_url: format!("{}/files/text", signer.action),
            text_name,
            back_url: signer.action,
            back_label: "Back".to_string(),
            signed: None,
            pending: signer.signers,
        };
        return Ok(Some(lay_out(view, layout).await?));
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
        pending: Vec::new(),
    };

    Ok(Some(lay_out(view, layout).await?))
}

/// (ai) The version a reviewer was asked to review, printable and as a PDF, through their link or their account.
pub async fn reviewer_printout(key: counterparty::ReviewerKey<'_>) -> laravel::Result<Option<PrintoutDto>> {
    let Some((document_id, version_id, action)) = counterparty::status::reviewer_document(key).await? else {
        return Ok(None);
    };
    let Some(view) = documents::status::view_at(document_id, version_id).await? else {
        return Ok(None);
    };
    let layout = Layout {
        pdf_url: format!("{action}/pdf"),
        text_url: format!("{action}/text"),
        text_name: text_name(&view.title, &short(&view.version)),
        back_url: action,
        back_label: "Back to the review".to_string(),
        signed: None,
        pending: Vec::new(),
    };

    Ok(Some(lay_out(view, layout).await?))
}

/// (ai) A reviewer's copy of the text they were asked to review: the same canonical file anyone can hash.
pub async fn reviewer_text(key: counterparty::ReviewerKey<'_>) -> laravel::Result<Option<(String, String)>> {
    let Some((document_id, version_id, _)) = counterparty::status::reviewer_document(key).await? else {
        return Ok(None);
    };
    Ok(documents::status::view_at(document_id, version_id)
        .await?
        .map(|view| (text_name(&view.title, &short(&view.version)), view.canonical_text)))
}

/// (ai) What differs between printouts: where the text downloads from, where "back" goes, and any signatures.
struct Layout {
    pdf_url: String,
    text_url: String,
    text_name: String,
    back_url: String,
    back_label: String,
    signed: Option<SignedPrintDto>,
    pending: Vec<signing::SignerDto>,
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
        fingerprint: hashing::fingerprint_of(&view.content_hash, &view.canonical_text),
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
        pending: layout.pending,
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
