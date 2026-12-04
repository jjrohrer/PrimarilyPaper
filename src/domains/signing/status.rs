use laravel::str::Uuid;

use super::models::SignatureRequest;
use super::{PartyDto, RequestState, SendableDto, SignatureRequestDto, SignerViewDto, SigningPageDto, ops};
use crate::domains::documents::blocks::BlockKind;
use crate::domains::{documents, hashing};
use crate::models::User;

/// (ai) An agreement's signing page; None when the agreement is missing or another team's.
pub async fn page(team_id: Uuid, document_id: Uuid) -> laravel::Result<Option<SigningPageDto>> {
    let Some(current) = documents::status::current_in_team(team_id, document_id).await? else {
        return Ok(None);
    };
    let published = documents::status::published_in_team(team_id, document_id).await?;
    let unpublished_drafts = documents::status::publications(team_id, document_id)
        .await?
        .is_some_and(|publications| publications.pending.is_some());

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
                .map(|field| PartyDto {
                    party: field.heading.clone().unwrap_or_default(),
                    organization: Some(field.text.trim().to_string()).filter(|text| !text.is_empty()),
                })
                .collect()
        } else {
            ["Party 1", "Party 2"]
                .into_iter()
                .map(|party| PartyDto {
                    party: party.to_string(),
                    organization: None,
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
        }
    });
    let latest = sendable.as_ref().map(|sendable| sendable.version.clone());

    let mut requests = Vec::new();
    for request in SignatureRequest::query()
        .filter(SignatureRequest::document_id.eq(document_id))
        .order_by(SignatureRequest::created_at.desc())
        .get()
        .await?
    {
        let state = request.state();
        let sent_by = User::find(request.sent_by)
            .await?
            .map(|user| user.name)
            .unwrap_or_default();
        let signers = ops::signers_of(request.id).await?;
        requests.push(SignatureRequestDto {
            id: request.id,
            superseded_by: latest
                .clone()
                .filter(|latest| state == RequestState::Open && *latest != request.version),
            version: request.version,
            content_hash: request.content_hash,
            sent_by,
            sent_at: request.created_at,
            state,
            completed_at: request.completed_at,
            signers: signers.into_iter().map(|signer| signer.into_dto(true)).collect(),
        });
    }

    Ok(Some(SigningPageDto {
        id: current.id,
        title: current.title,
        sendable,
        unpublished_drafts,
        requests,
    }))
}

/// (ai) What a signer's link shows; None when the link is unknown.
pub async fn for_signer(token: &str) -> laravel::Result<Option<SignerViewDto>> {
    let Some((signer, request)) = ops::by_token(token).await? else {
        return Ok(None);
    };
    let Some(view) = documents::status::view_at(request.document_id, request.version_id).await? else {
        return Ok(None);
    };
    let sent_by = User::find(request.sent_by)
        .await?
        .map(|user| user.name)
        .unwrap_or_default();
    let me_id = signer.id;
    let signers: Vec<_> = ops::signers_of(request.id)
        .await?
        .into_iter()
        .map(|each| each.into_dto(false))
        .collect();
    let me = signers
        .iter()
        .find(|each| each.id == me_id)
        .cloned()
        .ok_or_else(|| laravel::Error::msg("(ai) a signer is among their request's signers"))?;

    Ok(Some(SignerViewDto {
        fingerprint: hashing::fingerprint(&request.content_hash),
        title: request.title.clone(),
        version: request.version.clone(),
        sent_by,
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
pub(super) fn short(number: &str) -> String {
    number.strip_suffix(".0").unwrap_or(number).to_string()
}
