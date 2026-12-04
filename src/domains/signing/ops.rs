use laravel::mail;
use laravel::mail::Attachment;
use laravel::model::create;
use laravel::str::{self, Uuid};
use laravel::url;

use super::mail::{SignatureRequestEmail, SignedCopyEmail};
use super::models::{SignatureRequest, Signer};
use super::{NewSignerDto, RequestState, SendRefusal, SignRefusal, status};
use crate::domains::inbox::{self, InboxTone, NewInboxItemDto};
use crate::domains::{documents, hashing};
use crate::models::User;

/// (ai) Sends the newest published version of one of the team's agreements for signature: one request pinning that
/// version and its hash, and an emailed link for each signer. None when the agreement is missing or another team's.
pub async fn send(
    team_id: Uuid,
    document_id: Uuid,
    sender: &User,
    signers: Vec<NewSignerDto>,
) -> laravel::Result<Option<Result<Uuid, SendRefusal>>> {
    let Some(current) = documents::status::current_in_team(team_id, document_id).await? else {
        return Ok(None);
    };
    let Some(published) = documents::status::published_in_team(team_id, document_id).await? else {
        return Ok(Some(Err(SendRefusal::NotPublished)));
    };
    if status::open_request(document_id).await?.is_some() {
        return Ok(Some(Err(SendRefusal::AlreadyOut)));
    }
    let mut emails: Vec<String> = signers
        .iter()
        .map(|signer| signer.email.trim().to_lowercase())
        .collect();
    emails.sort();
    emails.dedup();
    if emails.len() != signers.len() {
        return Ok(Some(Err(SendRefusal::SameEmailTwice)));
    }

    let version = status::short(&published.version);
    let request = create!(SignatureRequest {
        team_id,
        document_id,
        version_id: published.version_id,
        version: version.as_str(),
        content_hash: published.content_hash.as_str(),
        title: current.title.as_str(),
        sent_by: sender.id,
    })
    .await?;

    for (position, signer) in signers.into_iter().enumerate() {
        let token = str::random(48);
        let email = signer.email.trim().to_lowercase();
        create!(Signer {
            signature_request_id: request.id,
            position: position as i32,
            party: signer.party.trim(),
            organization: signer
                .organization
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty()),
            name: signer.name.trim(),
            email: email.as_str(),
            token_hash: hashing::sha256(&token),
        })
        .await?;
        mail::to(email.as_str())
            .queue(SignatureRequestEmail {
                sender: sender.name.clone(),
                title: current.title.clone(),
                version: version.clone(),
                party: signer.party.trim().to_string(),
                hash: published.content_hash.clone(),
                url: url::to(&format!("/sign/{token}")),
            })
            .await?;
    }

    Ok(Some(Ok(request.id)))
}

/// (ai) Notes the first time a signer opens their link, so the sender can see it was read.
pub async fn mark_viewed(token: &str) -> laravel::Result<()> {
    Signer::query()
        .filter(Signer::token_hash.eq(hashing::sha256(token)))
        .filter(Signer::viewed_at.is_null())
        .update()
        .viewed_at(laravel::now())
        .await?;

    Ok(())
}

/// (ai) Signs with a typed name. Refused when already signed, when the request is closed, or when the pinned version
/// no longer compiles to the hash that was sent. The last signature completes the request and sends everyone the
/// signed copy. None when the link is unknown.
pub async fn sign(
    token: &str,
    typed_name: &str,
    ip: &str,
    user_agent: Option<&str>,
) -> laravel::Result<Option<Result<(), SignRefusal>>> {
    let Some((signer, request)) = by_token(token).await? else {
        return Ok(None);
    };
    if signer.signed_at.is_some() {
        return Ok(Some(Err(SignRefusal::AlreadySigned)));
    }
    if let Some(why) = closed(&request) {
        return Ok(Some(Err(SignRefusal::Closed(why))));
    }
    let intact = matches!(
        documents::status::view_at(request.document_id, request.version_id).await,
        Ok(Some(view)) if view.content_hash == request.content_hash
    );
    if !intact {
        return Ok(Some(Err(SignRefusal::Changed)));
    }

    Signer::query()
        .filter(Signer::id.eq(signer.id))
        .update()
        .signed_at(laravel::now())
        .signed_name(Some(typed_name.trim().to_string()))
        .signed_ip(Some(ip.to_string()))
        .signed_user_agent(user_agent.map(str::to_string))
        .await?;

    let everyone = signers_of(request.id).await?;
    let signed = everyone.iter().filter(|each| each.signed_at.is_some()).count();
    if signed == everyone.len() {
        complete(&request, &everyone).await?;
    } else {
        tell_sender(
            &request,
            InboxTone::Info,
            format!("{} signed {}", signer.name, request.title),
            format!(
                "{signed} of {} signatures so far, on version {}.",
                everyone.len(),
                request.version
            ),
        )
        .await?;
    }

    Ok(Some(Ok(())))
}

/// (ai) Declines to sign, which closes the request for everyone; the sender hears why.
pub async fn decline(token: &str, reason: Option<&str>) -> laravel::Result<Option<Result<(), SignRefusal>>> {
    let Some((signer, request)) = by_token(token).await? else {
        return Ok(None);
    };
    if signer.signed_at.is_some() {
        return Ok(Some(Err(SignRefusal::AlreadySigned)));
    }
    if let Some(why) = closed(&request) {
        return Ok(Some(Err(SignRefusal::Closed(why))));
    }
    let reason = reason.map(str::trim).filter(|reason| !reason.is_empty());

    Signer::query()
        .filter(Signer::id.eq(signer.id))
        .update()
        .declined_at(laravel::now())
        .decline_reason(reason.map(str::to_string))
        .await?;
    SignatureRequest::query()
        .filter(SignatureRequest::id.eq(request.id))
        .update()
        .declined_at(laravel::now())
        .await?;
    tell_sender(
        &request,
        InboxTone::Warning,
        format!("{} declined to sign {}", signer.name, request.title),
        reason.map_or_else(|| "No reason given.".to_string(), |reason| format!("“{reason}”")),
    )
    .await?;

    Ok(Some(Ok(())))
}

/// (ai) Withdraws an open request; its links stop working. False when it isn't the team's or isn't open.
pub async fn cancel(team_id: Uuid, document_id: Uuid, id: Uuid) -> laravel::Result<bool> {
    let Some(request) = SignatureRequest::query()
        .filter(SignatureRequest::id.eq(id))
        .filter(SignatureRequest::team_id.eq(team_id))
        .filter(SignatureRequest::document_id.eq(document_id))
        .first()
        .await?
    else {
        return Ok(false);
    };
    if request.state() != RequestState::Open {
        return Ok(false);
    }

    SignatureRequest::query()
        .filter(SignatureRequest::id.eq(id))
        .update()
        .cancelled_at(laravel::now())
        .await?;

    Ok(true)
}

pub(super) async fn by_token(token: &str) -> laravel::Result<Option<(Signer, SignatureRequest)>> {
    let Some(signer) = Signer::first_where(Signer::token_hash.eq(hashing::sha256(token))).await? else {
        return Ok(None);
    };
    let request = SignatureRequest::find(signer.signature_request_id).await?;

    Ok(request.map(|request| (signer, request)))
}

pub(super) async fn signers_of(request_id: Uuid) -> laravel::Result<Vec<Signer>> {
    Signer::query()
        .filter(Signer::signature_request_id.eq(request_id))
        .order_by(Signer::position.asc())
        .get()
        .await
}

fn closed(request: &SignatureRequest) -> Option<&'static str> {
    match request.state() {
        RequestState::Open => None,
        RequestState::Completed => Some("everyone has signed"),
        RequestState::Declined => Some("someone declined to sign"),
        RequestState::Cancelled => Some("the sender withdrew it"),
    }
}

/// (ai) Everyone signed: close the request, email each signer (and the sender) the signed text, and tell the sender.
async fn complete(request: &SignatureRequest, signers: &[Signer]) -> laravel::Result<()> {
    SignatureRequest::query()
        .filter(SignatureRequest::id.eq(request.id))
        .update()
        .completed_at(laravel::now())
        .await?;

    let view = documents::status::view_at(request.document_id, request.version_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("(ai) a signed version is always there"))?;
    let signatures: Vec<String> = signers
        .iter()
        .map(|signer| {
            let side = match &signer.organization {
                Some(organization) => format!("{} ({organization})", signer.party),
                None => signer.party.clone(),
            };
            format!(
                "{} for {side}, {}",
                signer.signed_name.as_deref().unwrap_or(&signer.name),
                signer
                    .signed_at
                    .map(|at| at.to_string())
                    .unwrap_or_else(|| "just now".to_string()),
            )
        })
        .collect();
    let file_name = format!("{} v{}.txt", request.title.replace(['/', '\\'], "-"), request.version);

    let mut recipients: Vec<String> = signers.iter().map(|signer| signer.email.clone()).collect();
    if let Some(sender) = User::find(request.sent_by).await? {
        recipients.push(sender.email.to_lowercase());
    }
    recipients.sort();
    recipients.dedup();
    for email in recipients {
        mail::to(email.as_str())
            .queue(SignedCopyEmail {
                title: request.title.clone(),
                version: request.version.clone(),
                hash: request.content_hash.clone(),
                file_name: file_name.clone(),
                signatures: signatures.clone(),
                text: Attachment::from_bytes(view.canonical_text.clone().into_bytes(), file_name.clone()),
            })
            .await?;
    }

    tell_sender(
        request,
        InboxTone::Success,
        format!("Everyone signed {}", request.title),
        format!(
            "Version {} is signed by all {} signers. Everyone was emailed the signed text.",
            request.version,
            signers.len()
        ),
    )
    .await
}

async fn tell_sender(request: &SignatureRequest, tone: InboxTone, title: String, body: String) -> laravel::Result<()> {
    inbox::ops::deliver(
        request.sent_by,
        NewInboxItemDto {
            tone,
            title,
            body: Some(body),
            link: Some(format!("/agreements/{}/signatures", request.document_id)),
        },
    )
    .await
}
