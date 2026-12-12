use laravel::str::Uuid;

use super::models::{SignatureRequest, Signer};
use super::{
    LogEntryDto, PartyDto, RequestState, SendableDto, SignatureRequestDto, SignedCopyDto, SignedFile, SignedFilesDto,
    SignerKey, SignerViewDto, SigningLogDto, SigningPageDto, WaitingDto, ops, record,
};
use crate::domains::documents::blocks::BlockKind;
use crate::domains::{documents, hashing};
use crate::models::User;

/// (ai) An agreement's signing page; None when the agreement is missing or another team's.
pub async fn page(viewer: &User, team_id: Uuid, document_id: Uuid) -> laravel::Result<Option<SigningPageDto>> {
    let Some(current) = documents::status::current_in_team(team_id, document_id).await? else {
        return Ok(None);
    };
    let published = documents::status::published_in_team(team_id, document_id).await?;
    let unpublished_drafts = documents::status::publications(team_id, document_id, None)
        .await?
        .is_some_and(|publications| publications.pending.is_some());
    let named_signer = crate::domains::counterparty::status::named_signatory(document_id)
        .await?
        .map(|(signer, organization)| super::NamedSignerDto {
            name: signer.name,
            email: signer.email,
            title: signer.title,
            organization,
        });

    let sendable = published.as_ref().map(|view| {
        let fields: Vec<_> = view
            .sections
            .iter()
            .filter(|section| section.kind == BlockKind::Field)
            .collect();
        // (ai) Every Common Paper Cover Page starts with its two parties ("Provider", "Customer").
        let parties = if fields.len() >= 2 {
            fields[..2]
                .iter()
                .map(|field| {
                    let party = field.heading.clone().unwrap_or_default();
                    let address = format!("{party} Notice Address");
                    let on_cover = fields
                        .iter()
                        .find(|other| other.heading.as_deref() == Some(address.as_str()));
                    PartyDto {
                        notice_on_cover: on_cover.is_some(),
                        notice_address: on_cover
                            .map(|other| other.text.trim().to_string())
                            .filter(|text| !text.is_empty()),
                        organization: Some(super::short_name(&field.text)).filter(|text| !text.is_empty()),
                        person: super::describes_a_person(&field.text),
                        party,
                    }
                })
                .collect()
        } else {
            ["Party 1", "Party 2"]
                .into_iter()
                .map(|party| PartyDto {
                    party: party.to_string(),
                    organization: None,
                    person: false,
                    notice_address: None,
                    notice_on_cover: false,
                })
                .collect()
        };
        SendableDto {
            version: short(&view.version),
            content_hash: view.content_hash.clone(),
            parties,
            unfilled: fields
                .iter()
                .filter(|field| field.text.trim().is_empty())
                .filter_map(|field| field.heading.clone())
                .collect(),
            named_signer,
        }
    });
    let latest = sendable.as_ref().map(|sendable| sendable.version.clone());

    let all = SignatureRequest::query()
        .filter(SignatureRequest::document_id.eq(document_id))
        .order_by(SignatureRequest::created_at.desc())
        .get()
        .await?;
    let log = check_log(&all);
    let mut requests = Vec::new();
    for request in all {
        let state = request.state();
        let sent_by = User::find(request.sent_by)
            .await?
            .map(|user| user.name)
            .unwrap_or_default();
        let signers = ops::signers_of(request.id).await?;
        let viewer_email = viewer.email.to_lowercase();
        let mine = signers
            .iter()
            .find(|signer| {
                state == RequestState::Open
                    && signer.email == viewer_email
                    && signer.signed_at.is_none()
                    && signer.declined_at.is_none()
            })
            .map(|signer| signer.id);
        requests.push(SignatureRequestDto {
            id: request.id,
            mine,
            superseded_by: latest
                .clone()
                .filter(|latest| state == RequestState::Open && *latest != request.version),
            record_number: request.record_number,
            record_hash: request.record_hash,
            version: request.version,
            content_hash: request.content_hash,
            sent_by,
            sent_by_me: request.sent_by == viewer.id,
            sent_at: request.created_at,
            state,
            completed_at: request.completed_at,
            signers: signers
                .into_iter()
                .map(|signer| {
                    let can_remind = state == RequestState::Open && signer.remindable();
                    super::SignerDto {
                        can_remind,
                        ..signer.into_dto(true)
                    }
                })
                .collect(),
        });
    }

    Ok(Some(SigningPageDto {
        id: current.id,
        title: current.title,
        sendable,
        unpublished_drafts,
        requests,
        log,
    }))
}

/// (ai) Walks an agreement's signing log in order. Each record must still hash to what was logged when it was sent,
/// carry the next number, and name the record before it. The first failure is marked; later entries can't be
/// vouched for after a break, so the log as a whole is then not intact.
fn check_log(requests: &[SignatureRequest]) -> SigningLogDto {
    let mut logged: Vec<_> = requests
        .iter()
        .filter(|request| request.record_number.is_some())
        .collect();
    logged.sort_by_key(|request| request.record_number);

    let mut entries = Vec::new();
    let mut intact = true;
    let mut previous: Option<&str> = None;
    for (index, request) in logged.into_iter().enumerate() {
        let number = request.record_number.unwrap_or_default();
        let record_hash = request.record_hash.clone().unwrap_or_default();
        let problem = if number != index as i32 + 1 {
            Some(format!("Record {} is missing from the log.", index + 1))
        } else if request.record.as_deref().map(hashing::sha256).as_deref() != Some(record_hash.as_str()) {
            Some("This record has changed since it was sent.".to_string())
        } else if request.previous_record_hash.as_deref() != previous {
            Some(format!("This record doesn't name record {index} as the one before it."))
        } else {
            None
        };
        intact &= problem.is_none();
        entries.push(LogEntryDto {
            request_id: request.id,
            number,
            version: request.version.clone(),
            completed_at: request.completed_at,
            previous_record_hash: request.previous_record_hash.clone(),
            problem,
            record_hash,
        });
        previous = request.record_hash.as_deref();
    }

    SigningLogDto { entries, intact }
}

/// (ai) What a signer's link (or their page in the app) shows; None when the signer can't be reached that way.
pub async fn for_signer(key: SignerKey<'_>) -> laravel::Result<Option<SignerViewDto>> {
    let action = match key {
        SignerKey::Token(token) => format!("/sign/{token}"),
        SignerKey::Account(_, id) => format!("/signatures/{id}"),
    };
    let Some((signer, request)) = ops::find(key).await? else {
        return Ok(None);
    };
    let Some(view) = documents::status::view_at(request.document_id, request.version_id).await? else {
        return Ok(None);
    };
    let sender = User::find(request.sent_by).await?;
    let sent_by_me = sender
        .as_ref()
        .is_some_and(|sender| sender.email.to_lowercase() == signer.email);
    let sent_by = sender.map(|user| user.name).unwrap_or_default();
    let me_id = signer.id;
    let rows = ops::signers_of(request.id).await?;
    let seals = completed_seals(&request, &rows);
    let signers: Vec<_> = rows.into_iter().map(|each| each.into_dto(false)).collect();
    let me = signers
        .iter()
        .find(|each| each.id == me_id)
        .cloned()
        .ok_or_else(|| laravel::Error::msg("(ai) a signer is among their request's signers"))?;

    let files = files(&request, &action);
    Ok(Some(SignerViewDto {
        superseded_by: newer_version(&request).await?,
        files,
        completed_at: request.completed_at,
        record_number: request.record_number,
        record_hash: request.record_hash.clone(),
        seals,
        standard_check: crate::domains::templates::status::check_standard(
            view.standard.as_deref(),
            &view.canonical_text,
        )?,
        since_review: if sent_by_me {
            None
        } else {
            match crate::domains::counterparty::status::since_review(
                request.document_id,
                &signer.email,
                request.version_id,
            )
            .await?
            {
                Some(review) => Some(review),
                None => since_opened(&request, &signer.email).await?,
            }
        },
        document_id: request.document_id,
        version_id: request.version_id,
        action,
        fingerprint: hashing::fingerprint_of(&request.content_hash, &view.canonical_text),
        title: request.title.clone(),
        version: request.version.clone(),
        sent_by,
        sent_by_me,
        state: request.state(),
        me,
        signers,
        sections: view.sections,
    }))
}

pub(super) async fn open_request(document_id: Uuid) -> laravel::Result<Option<Uuid>> {
    Ok(SignatureRequest::query()
        .filter(SignatureRequest::document_id.eq(document_id))
        .filter(SignatureRequest::completed_at.is_null())
        .filter(SignatureRequest::declined_at.is_null())
        .filter(SignatureRequest::cancelled_at.is_null())
        .first()
        .await?
        .map(|request| request.id))
}

/// (ai) Published versions read as "1.0", "1.1"; the store keeps all three parts.
/// (ai) A version published since this open request went out, if any: signing the older one is then a deliberate
/// choice (a lawyer nearly signed 1.0 believing a change accepted into 1.1 was in it).
pub(super) async fn newer_version(request: &SignatureRequest) -> laravel::Result<Option<String>> {
    if request.state() != RequestState::Open {
        return Ok(None);
    }
    Ok(
        documents::status::published_in_team(request.team_id, request.document_id)
            .await?
            .map(|view| short(&view.version))
            .filter(|latest| *latest != request.version),
    )
}

pub(super) fn short(number: &str) -> String {
    number.strip_suffix(".0").unwrap_or(number).to_string()
}

/// (ai) Where each of the team's agreements stands on signing, for the agreement list: the newest request's state.
pub async fn states_for(team_id: Uuid) -> laravel::Result<std::collections::HashMap<Uuid, super::SigningStateDto>> {
    let mut states = std::collections::HashMap::new();
    for request in SignatureRequest::query()
        .filter(SignatureRequest::team_id.eq(team_id))
        .order_by(SignatureRequest::created_at.asc())
        .get()
        .await?
    {
        let state = request.state();
        if state != RequestState::Cancelled {
            states.insert(
                request.document_id,
                super::SigningStateDto {
                    state,
                    version: request.version,
                    title: request.title,
                },
            );
        }
    }

    Ok(states)
}

/// (ai) Every signature request sent to this person's email, newest first, with where it stands.
pub async fn shared_with(user: &User) -> laravel::Result<Vec<crate::domains::counterparty::SharedDto>> {
    let mut shared = Vec::new();
    for signer in Signer::query()
        .filter(Signer::email.eq(user.email.to_lowercase()))
        .order_by(Signer::created_at.desc())
        .get()
        .await?
    {
        let Some(request) = SignatureRequest::find(signer.signature_request_id).await? else {
            continue;
        };
        if request.sent_by == user.id {
            continue;
        }
        let sent_by = User::find(request.sent_by)
            .await?
            .map(|user| user.name)
            .unwrap_or_default();
        let state = match (request.state(), signer.signed_at.is_some()) {
            (RequestState::Completed, _) => "Signed by all parties",
            (RequestState::Declined, _) => "Declined",
            (RequestState::Cancelled, _) => "Withdrawn by the sender",
            (RequestState::Open, true) => "You signed; waiting for the others",
            (RequestState::Open, false) => "Waiting for your signature",
        };
        shared.push(crate::domains::counterparty::SharedDto {
            document_id: request.document_id,
            link: format!("/signatures/{}", signer.id),
            at: request.completed_at.unwrap_or(request.created_at),
            title: request.title,
            version: request.version,
            sent_by,
            state: state.to_string(),
        });
    }
    Ok(shared)
}

/// (ai) Agreements waiting for this person's signature, on any team, for the agreement list.
pub async fn waiting_for(user: &User) -> laravel::Result<Vec<WaitingDto>> {
    let mut waiting = Vec::new();
    for (signer, request) in ops::waiting_for(user).await? {
        let sender = User::find(request.sent_by).await?;
        // (ai) The sender's side, when they sign too ("Lumen Labs"): who the card is from.
        let sent_by_organization = match &sender {
            Some(sender) => ops::signers_of(request.id)
                .await?
                .into_iter()
                .find(|each| each.email == sender.email.to_lowercase())
                .and_then(|each| each.organization)
                .map(|organization| super::short_name(&organization)),
            None => None,
        };
        waiting.push(WaitingDto {
            sent_by_me: request.sent_by == user.id,
            signer_id: signer.id,
            document_id: request.document_id,
            title: request.title,
            version: request.version,
            party: signer
                .organization
                .as_deref()
                .map(super::short_name)
                .filter(|organization| !organization.is_empty() && *organization != signer.name)
                .unwrap_or_default(),
            sent_by: sender.map(|sender| sender.name).unwrap_or_default(),
            sent_by_organization,
        });
    }
    Ok(waiting)
}

/// (ai) One of the team's signature requests as a signed copy; None when it isn't this agreement's or team's.
pub async fn copy(team_id: Uuid, document_id: Uuid, id: Uuid) -> laravel::Result<Option<SignedCopyDto>> {
    let Some(request) = team_request(team_id, document_id, id).await? else {
        return Ok(None);
    };
    let Some(view) = documents::status::view_at(request.document_id, request.version_id).await? else {
        return Ok(None);
    };
    let sent_by = User::find(request.sent_by)
        .await?
        .map(|user| user.name)
        .unwrap_or_default();
    let rows = ops::signers_of(request.id).await?;
    let seals = completed_seals(&request, &rows);
    let signers = rows.into_iter().map(|signer| signer.into_dto(true)).collect();

    Ok(Some(SignedCopyDto {
        seals,
        version_id: request.version_id,
        files: files(&request, &format!("/agreements/{document_id}/signatures/{id}")),
        document_id,
        title: request.title.clone(),
        version: request.version.clone(),
        sent_by,
        state: request.state(),
        completed_at: request.completed_at,
        signers,
        sections: view.sections,
        fingerprint: hashing::fingerprint_of(&request.content_hash, &view.canonical_text),
        record_number: request.record_number,
        record_hash: request.record_hash.clone(),
    }))
}

/// (ai) One file of a team's completed request, as (file name, contents).
pub async fn team_file(
    team_id: Uuid,
    document_id: Uuid,
    id: Uuid,
    file: SignedFile,
) -> laravel::Result<Option<(String, String)>> {
    match team_request(team_id, document_id, id).await? {
        Some(request) => pick(&request, file).await,
        None => Ok(None),
    }
}

/// (ai) One file of a signer's completed request, through their link or their account.
pub async fn signer_file(key: SignerKey<'_>, file: SignedFile) -> laravel::Result<Option<(String, String)>> {
    match ops::find(key).await? {
        Some((_, request)) => pick(&request, file).await,
        None => Ok(None),
    }
}

async fn pick(request: &SignatureRequest, file: SignedFile) -> laravel::Result<Option<(String, String)>> {
    if let Some([text, record]) = ops::signed_files(request).await? {
        return Ok(Some(match file {
            SignedFile::Text => text,
            SignedFile::Record => record,
        }));
    }
    // (ai) Before everyone has signed, the text to sign is still theirs to download and read (a lawyer asked for it);
    // the signature record only exists once it's complete.
    if file == SignedFile::Record {
        return Ok(None);
    }
    Ok(documents::status::view_at(request.document_id, request.version_id)
        .await?
        .map(|view| (super::record::text_name(request), view.canonical_text)))
}

async fn team_request(team_id: Uuid, document_id: Uuid, id: Uuid) -> laravel::Result<Option<SignatureRequest>> {
    SignatureRequest::query()
        .filter(SignatureRequest::id.eq(id))
        .filter(SignatureRequest::team_id.eq(team_id))
        .filter(SignatureRequest::document_id.eq(document_id))
        .first()
        .await
}

/// (ai) The seal chain, once everyone has signed; empty before.
fn completed_seals(request: &SignatureRequest, signers: &[super::models::Signer]) -> Vec<super::SealDto> {
    if request.state() == RequestState::Completed {
        super::seals::of(&request.content_hash, signers)
    } else {
        Vec::new()
    }
}

fn files(request: &SignatureRequest, base: &str) -> Option<SignedFilesDto> {
    (request.state() == RequestState::Completed).then(|| SignedFilesDto {
        text_name: record::text_name(request),
        text_url: format!("{base}/files/text"),
        record_name: record::record_name(request),
        record_url: format!("{base}/files/record"),
    })
}

/// (ai) The newest version of this agreement that everyone signed ("1.0"), if any: the agreement in force until a
/// later version is signed by everyone.
pub async fn signed_version(document_id: Uuid) -> laravel::Result<Option<String>> {
    Ok(SignatureRequest::query()
        .filter(SignatureRequest::document_id.eq(document_id))
        .filter(SignatureRequest::completed_at.is_not_null())
        .order_by(SignatureRequest::completed_at.desc())
        .first()
        .await?
        .map(|request| request.version))
}

/// (ai) The signer row for this email on any request for this agreement, newest first, if any.
pub async fn signer_on_document(document_id: Uuid, email: &str) -> laravel::Result<Option<Uuid>> {
    let email = email.to_lowercase();
    for request in SignatureRequest::query()
        .filter(SignatureRequest::document_id.eq(document_id))
        .order_by(SignatureRequest::created_at.desc())
        .get()
        .await?
    {
        if let Some(signer) = ops::signers_of(request.id)
            .await?
            .into_iter()
            .find(|signer| signer.email == email)
        {
            return Ok(Some(signer.id));
        }
    }
    Ok(None)
}

/// (ai) Whether this email was asked to sign this exact version (on any of its requests).
pub async fn asked_to_sign(version_id: Uuid, email: &str) -> laravel::Result<bool> {
    let email = email.to_lowercase();
    for request in SignatureRequest::query()
        .filter(SignatureRequest::version_id.eq(version_id))
        .get()
        .await?
    {
        if ops::signers_of(request.id)
            .await?
            .iter()
            .any(|signer| signer.email == email)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// (ai) Every completed signature request for one exact version: when everyone had signed, how many signed, and its
/// place in the agreement's signing log. For checking a copy of that version.
/// (ai) Who signed this version (its latest completed signing), in signing order: masked email and key.
pub async fn signers_of_version(version_id: Uuid) -> laravel::Result<Vec<super::PublicSignerDto>> {
    let Some(request) = SignatureRequest::query()
        .filter(SignatureRequest::version_id.eq(version_id))
        .filter(SignatureRequest::completed_at.is_not_null())
        .order_by(SignatureRequest::completed_at.desc())
        .first()
        .await?
    else {
        return Ok(Vec::new());
    };
    let mut rows = ops::signers_of(request.id).await?;
    rows.sort_by_key(|row| (row.signed_at, row.position));
    Ok(rows
        .iter()
        .map(|row| super::PublicSignerDto {
            shown: super::masked(&row.email),
            key: hashing::sha256(&row.email.to_lowercase()),
            signed_at: row.signed_at,
        })
        .collect())
}

pub async fn completed_for_version(version_id: Uuid) -> laravel::Result<Vec<super::CompletedDto>> {
    let mut completed = Vec::new();
    for request in SignatureRequest::query()
        .filter(SignatureRequest::version_id.eq(version_id))
        .filter(SignatureRequest::completed_at.is_not_null())
        .order_by(SignatureRequest::completed_at.asc())
        .get()
        .await?
    {
        let rows = ops::signers_of(request.id).await?;
        completed.push(super::CompletedDto {
            signed_fingerprint: completed_seals(&request, &rows).last().map(|last| last.seal.clone()),
            completed_at: request.completed_at.unwrap_or(request.updated_at),
            signers: rows.len(),
            record_number: request.record_number,
            record_hash: request.record_hash,
        });
    }
    Ok(completed)
}

/// (ai) For a signer who never reviewed but opened an earlier signing request for this agreement: what changed
/// since that version, so a fresh request for a newer one doesn't arrive without "what changed" (lawyer round 4,
/// item 7). None when there's no such earlier version or nothing changed.
async fn since_opened(
    request: &SignatureRequest,
    email: &str,
) -> laravel::Result<Option<crate::domains::counterparty::SinceReviewDto>> {
    let mut earlier: Option<SignatureRequest> = None;
    for other in SignatureRequest::query()
        .filter(SignatureRequest::document_id.eq(request.document_id))
        .filter(SignatureRequest::version_id.ne(request.version_id))
        .order_by(SignatureRequest::created_at.desc())
        .get()
        .await?
    {
        let opened = Signer::query()
            .filter(Signer::signature_request_id.eq(other.id))
            .filter(Signer::email.eq(email.trim().to_lowercase()))
            .filter(Signer::viewed_at.is_not_null())
            .first()
            .await?
            .is_some();
        if opened {
            earlier = Some(other);
            break;
        }
    }
    let Some(earlier) = earlier else {
        return Ok(None);
    };
    let (Some(older), Some(newer)) = (
        documents::status::blocks_at(earlier.version_id).await?,
        documents::status::blocks_at(request.version_id).await?,
    ) else {
        return Ok(None);
    };
    let changes = documents::changes::between(&older, &newer);
    if changes.is_empty() {
        return Ok(None);
    }
    Ok(Some(crate::domains::counterparty::SinceReviewDto {
        since: earlier
            .version
            .strip_suffix(".0")
            .unwrap_or(&earlier.version)
            .to_string(),
        changes,
        version_notes: documents::status::version_notes_between(
            request.document_id,
            earlier.version_id,
            request.version_id,
        )
        .await?,
        decisions: Vec::new(),
        review_url: None,
    }))
}
