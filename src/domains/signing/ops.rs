use laravel::mail;
use laravel::mail::Attachment;
use laravel::model::create;
use laravel::str::{self, Uuid};
use laravel::url;

use laravel::time::{Dates, ToSpan};

use super::mail::{SignatureReminderEmail, SignatureRequestEmail, SignedCopyEmail};
use super::models::{SignatureRequest, Signer};
use super::{
    ChangeEmailRefusal, NewSignerDto, RemindRefusal, RequestState, SendRefusal, SignRefusal, SignerKey, record, status,
};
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
    if documents::status::current_in_team(team_id, document_id)
        .await?
        .is_none()
    {
        return Ok(None);
    }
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
        title: published.title.as_str(),
        sent_by: sender.id,
    })
    .await?;

    for (position, signer) in signers.into_iter().enumerate() {
        let token = str::random(48);
        let email = signer.email.trim().to_lowercase();
        let row = create!(Signer {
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
            title: trimmed(signer.title.as_deref()),
            // (ai) Where the Cover Page has this party's notice address field, it is the one source: a different
            // address sent with the form can't contradict the signed text.
            notice_address: match cover_notice(&published, &signer.party) {
                Some(on_cover) => on_cover,
                None => trimmed(signer.notice_address.as_deref()),
            },
            token_hash: hashing::sha256(&token),
            reminders: 0,
        })
        .await?;
        // (ai) Someone with an account (the sender, a colleague) can also sign from inside the app.
        if let Some(account) = User::first_where(User::email.eq(email.as_str())).await? {
            please_sign(&account, &row, &request, sender).await?;
        }
        mail::to(email.as_str())
            .queue(SignatureRequestEmail {
                sender: sender.name.clone(),
                title: published.title.clone(),
                version: version.clone(),
                party: signer.party.trim().to_string(),
                hash: published.content_hash.clone(),
                url: url::to(&format!("/sign/{token}")),
            })
            .await?;
    }

    Ok(Some(Ok(request.id)))
}

/// (ai) Notes the first time a signer opens their link (or their signing page in the app), so the sender can see
/// it was read.
pub async fn mark_viewed(key: SignerKey<'_>) -> laravel::Result<()> {
    if let Some((signer, _)) = find(key).await? {
        Signer::query()
            .filter(Signer::id.eq(signer.id))
            .filter(Signer::viewed_at.is_null())
            .update()
            .viewed_at(laravel::now())
            .await?;
    }

    Ok(())
}

/// (ai) Signs with a typed name. Refused when already signed, when the request is closed, or when the pinned version
/// no longer compiles to the hash that was sent. The last signature completes the request and sends everyone the
/// signed copy. None when the link is unknown.
pub async fn sign(
    key: SignerKey<'_>,
    typed_name: &str,
    ip: &str,
    user_agent: Option<&str>,
    older_confirmed: bool,
) -> laravel::Result<Option<Result<bool, SignRefusal>>> {
    let Some((signer, request)) = find(key).await? else {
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
    if let Some(newer) = super::status::newer_version(&request).await?
        && !older_confirmed
    {
        return Ok(Some(Err(SignRefusal::Superseded(newer, request.version.clone()))));
    }

    Signer::query()
        .filter(Signer::id.eq(signer.id))
        .update()
        .signed_at(laravel::now())
        .signed_name(Some(typed_name.trim().to_string()))
        .signed_ip(Some(ip.to_string()))
        .signed_user_agent(user_agent.map(str::to_string))
        .await?;

    settle_please_sign(&signer).await?;

    let everyone = signers_of(request.id).await?;
    let signed = everyone.iter().filter(|each| each.signed_at.is_some()).count();
    let everyone_signed = signed == everyone.len();
    // (ai) The sender signing their own request doesn't need a note saying so.
    let sender_signed = User::find(request.sent_by)
        .await?
        .is_some_and(|sender| sender.email.eq_ignore_ascii_case(&signer.email));
    if everyone_signed {
        complete(&request, &everyone).await?;
    } else if !sender_signed {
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

    Ok(Some(Ok(everyone_signed)))
}

/// (ai) Declines to sign, which closes the request for everyone; the sender hears why.
/// (ai) A signer asks to review first, as counsel would (a lawyer found a cold signer could only decline): opens a
/// counterparty review for them and tells the sender. The request stays open, so they can still sign. Returns the
/// review (invitation id, link token), or why not; None when the signer can't be found that way.
pub async fn ask_to_review(key: SignerKey<'_>) -> laravel::Result<Option<Result<(Uuid, String), String>>> {
    let Some((signer, request)) = find(key).await? else {
        return Ok(None);
    };
    if signer.signed_at.is_some() {
        return Ok(Some(Err(SignRefusal::AlreadySigned.to_string())));
    }
    if let Some(why) = closed(&request) {
        return Ok(Some(Err(SignRefusal::Closed(why).to_string())));
    }
    let Some(sender) = User::find(request.sent_by).await? else {
        return Ok(None);
    };
    let review = crate::domains::counterparty::ops::review_for_signer(
        request.team_id,
        request.document_id,
        &sender,
        crate::domains::counterparty::NewInvitationDto {
            name: signer.name.clone(),
            email: signer.email.clone(),
            organization: signer.organization.clone(),
            message: None,
            advisor: false,
            by_link: false,
        },
    )
    .await?;
    let Some(review) = review else {
        return Ok(None);
    };
    match review {
        Ok(opened) => {
            tell_sender(
                &request,
                InboxTone::Info,
                format!("{} asked to review {} before signing", signer.name, request.title),
                format!(
                    "{} opened a review of version {} and can propose changes. The signing request stays open.",
                    signer.name, request.version
                ),
            )
            .await?;
            Ok(Some(Ok(opened)))
        }
        Err(refusal) => Ok(Some(Err(refusal.to_string()))),
    }
}

pub async fn decline(key: SignerKey<'_>, reason: Option<&str>) -> laravel::Result<Option<Result<(), SignRefusal>>> {
    let Some((signer, request)) = find(key).await? else {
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
    settle_please_sign(&signer).await?;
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
    // (ai) Each signer's "Please sign" is no longer a to-do; those with an account are told why it went.
    let sender = User::find(request.sent_by).await?;
    for signer in signers_of(request.id).await? {
        settle_please_sign(&signer).await?;
        if signer.signed_at.is_some() {
            continue;
        }
        let Some(account) = User::first_where(User::email.eq(signer.email.as_str())).await? else {
            continue;
        };
        if account.id == request.sent_by {
            continue;
        }
        inbox::ops::deliver(
            account.id,
            NewInboxItemDto {
                tone: InboxTone::Warning,
                title: format!("Signing withdrawn: {}", request.title),
                body: Some(format!(
                    "{} withdrew the request to sign version {}. There's nothing for you to sign.",
                    sender.as_ref().map_or("The sender", |sender| sender.name.as_str()),
                    request.version
                )),
                link: None,
            },
        )
        .await?;
    }

    Ok(true)
}

/// (ai) Withdraws every open signature request for an agreement (when it's archived). Returns how many.
pub async fn cancel_open(team_id: Uuid, document_id: Uuid) -> laravel::Result<usize> {
    let mut withdrawn = 0;
    for request in SignatureRequest::query()
        .filter(SignatureRequest::team_id.eq(team_id))
        .filter(SignatureRequest::document_id.eq(document_id))
        .get()
        .await?
    {
        if cancel(team_id, document_id, request.id).await? {
            withdrawn += 1;
        }
    }
    Ok(withdrawn)
}

/// (ai) The sender's team reminds one signer who hasn't signed: a fresh link by email, at most once a day. Returns
/// the signer's name. None when the request or signer isn't the team's.
pub async fn remind(
    team_id: Uuid,
    document_id: Uuid,
    request_id: Uuid,
    signer_id: Uuid,
) -> laravel::Result<Option<Result<String, RemindRefusal>>> {
    let Some(request) = SignatureRequest::query()
        .filter(SignatureRequest::id.eq(request_id))
        .filter(SignatureRequest::team_id.eq(team_id))
        .filter(SignatureRequest::document_id.eq(document_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let Some(signer) = Signer::query()
        .filter(Signer::id.eq(signer_id))
        .filter(Signer::signature_request_id.eq(request.id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    if request.state() != RequestState::Open {
        return Ok(Some(Err(RemindRefusal::Closed)));
    }
    if !signer.pending() {
        return Ok(Some(Err(RemindRefusal::Done(signer.name))));
    }
    if !signer.remindable() {
        return Ok(Some(Err(RemindRefusal::TooSoon(signer.name))));
    }
    send_reminder(&request, &signer).await?;

    Ok(Some(Ok(signer.name)))
}

/// (ai) Run hourly by the scheduler: anyone on an open request who still hasn't signed three days after their last
/// email gets a reminder, up to three reminders in all, so a forgotten request nudges itself along without nagging.
pub async fn send_due_reminders() -> laravel::Result<()> {
    let due_before = laravel::now().minus(3.days()).timestamp();
    for request in SignatureRequest::query()
        .filter(SignatureRequest::completed_at.is_null())
        .filter(SignatureRequest::declined_at.is_null())
        .filter(SignatureRequest::cancelled_at.is_null())
        .get()
        .await?
    {
        for signer in signers_of(request.id).await? {
            if signer.pending() && signer.reminders < 3 && signer.last_emailed() <= due_before {
                send_reminder(&request, &signer).await?;
            }
        }
    }

    Ok(())
}

/// (ai) Corrects a signer's email address (a typo, a different inbox) and sends them a fresh link there, as if the
/// request had gone to it in the first place: the old link stops working, and an account with the new address finds
/// it in its inbox. The sender never sees a link: links only ever go to the signer's own inbox, so nobody else can
/// sign in their name. Returns their name. None when the signer isn't on this agreement's request.
pub async fn change_email(
    team_id: Uuid,
    document_id: Uuid,
    request_id: Uuid,
    signer_id: Uuid,
    email: &str,
    sender: &User,
) -> laravel::Result<Option<Result<String, ChangeEmailRefusal>>> {
    let Some(request) = SignatureRequest::query()
        .filter(SignatureRequest::id.eq(request_id))
        .filter(SignatureRequest::team_id.eq(team_id))
        .filter(SignatureRequest::document_id.eq(document_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let Some(signer) = Signer::query()
        .filter(Signer::id.eq(signer_id))
        .filter(Signer::signature_request_id.eq(request.id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    // (ai) Moving a signer's link decides who can sign in their place, so only the person who sent the request may:
    // a teammate once moved the owner's own slot to themselves and signed as the owner.
    if request.sent_by != sender.id {
        let who = User::find(request.sent_by)
            .await?
            .map_or_else(|| "the sender".to_string(), |user| user.name);
        return Ok(Some(Err(ChangeEmailRefusal::NotSender(who))));
    }
    if request.state() != RequestState::Open {
        return Ok(Some(Err(ChangeEmailRefusal::Closed)));
    }
    if !signer.pending() {
        return Ok(Some(Err(ChangeEmailRefusal::Done(signer.name))));
    }
    let previous = signer.email.clone();
    let email = email.trim().to_lowercase();
    if signers_of(request.id)
        .await?
        .iter()
        .any(|each| each.id != signer.id && each.email == email)
    {
        return Ok(Some(Err(ChangeEmailRefusal::Taken)));
    }

    let token = str::random(48);
    Signer::query()
        .filter(Signer::id.eq(signer.id))
        .update()
        .email(email.clone())
        .token_hash(hashing::sha256(&token))
        .viewed_at(None::<laravel::time::Timestamp>)
        .reminded_at(None::<laravel::time::Timestamp>)
        .reminders(0)
        .await?;
    let signer = Signer::find(signer.id)
        .await?
        .ok_or_else(|| laravel::Error::msg("(ai) the signer was just updated"))?;
    // (ai) The old address hears that its link moved, by email and in its inbox; its "Please sign" is done.
    if previous != email {
        mail::to(previous.as_str())
            .queue(super::mail::SignerMovedEmail {
                changed_by: sender.name.clone(),
                title: request.title.clone(),
                version: request.version.clone(),
                party: signer.party.clone(),
                new_email: email.clone(),
            })
            .await?;
        if let Some(account) = User::first_where(User::email.eq(previous.as_str())).await? {
            inbox::ops::settle_leading_to(account.id, &format!("/signatures/{}", signer.id)).await?;
            inbox::ops::deliver(
                account.id,
                NewInboxItemDto {
                    tone: InboxTone::Warning,
                    title: format!("Your signing link for {} was moved", request.title),
                    body: Some(format!(
                        "{} sent it to {email} instead. If you didn't expect that, tell them now.",
                        sender.name
                    )),
                    link: None,
                },
            )
            .await?;
        }
    }
    if let Some(account) = User::first_where(User::email.eq(email.as_str())).await? {
        please_sign(&account, &signer, &request, sender).await?;
    }
    mail::to(email.as_str())
        .queue(SignatureRequestEmail {
            sender: sender.name.clone(),
            title: request.title.clone(),
            version: request.version.clone(),
            party: signer.party.clone(),
            hash: request.content_hash.clone(),
            url: url::to(&format!("/sign/{token}")),
        })
        .await?;

    Ok(Some(Ok(signer.name)))
}

/// (ai) Only a hash of each link is stored, so a reminder carries a new link and the earlier one stops working.
async fn send_reminder(request: &SignatureRequest, signer: &Signer) -> laravel::Result<()> {
    let token = str::random(48);
    Signer::query()
        .filter(Signer::id.eq(signer.id))
        .update()
        .token_hash(hashing::sha256(&token))
        .reminded_at(laravel::now())
        .reminders(signer.reminders + 1)
        .await?;
    let sender = User::find(request.sent_by)
        .await?
        .map(|user| user.name)
        .unwrap_or_default();

    mail::to(signer.email.as_str())
        .queue(SignatureReminderEmail {
            sender,
            title: request.title.clone(),
            version: request.version.clone(),
            party: signer.party.clone(),
            hash: request.content_hash.clone(),
            url: url::to(&format!("/sign/{token}")),
            sent_on: request.created_at.format("%b %-d, %Y"),
        })
        .await
}

/// (ai) A signer and their request, by emailed link or by signed-in account. An account reaches a signer only when
/// its (verified) email is the one the request was sent to, exactly as if the email had been opened.
pub(super) async fn find(key: SignerKey<'_>) -> laravel::Result<Option<(Signer, SignatureRequest)>> {
    let signer = match key {
        SignerKey::Token(token) => Signer::first_where(Signer::token_hash.eq(hashing::sha256(token))).await?,
        SignerKey::Account(user, id) => {
            Signer::query()
                .filter(Signer::id.eq(id))
                .filter(Signer::email.eq(user.email.to_lowercase()))
                .first()
                .await?
        }
    };
    let Some(signer) = signer else {
        return Ok(None);
    };
    let request = SignatureRequest::find(signer.signature_request_id).await?;

    Ok(request.map(|request| (signer, request)))
}

/// (ai) The open, unsigned signer rows sent to this person's email: "waiting for you to sign".
/// (ai) Ends a sentence with one full stop, even after a name that ends in one ("… for Lumen Labs, Inc.").
fn sentence(text: &str) -> String {
    if text.ends_with('.') {
        text.to_string()
    } else {
        format!("{text}.")
    }
}

fn trimmed(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// (ai) The inbox note asking someone with an account to sign: "Maya Chen asks you to sign version 1.0 as Party 2
/// (Globex)", or "Sign your copy" when they sent it themselves.
async fn please_sign(
    account: &User,
    signer: &Signer,
    request: &SignatureRequest,
    sender: &User,
) -> laravel::Result<()> {
    // (ai) "for Lumen Labs, Inc." when they sign for a company; nothing when they sign as themselves.
    let side = signer
        .organization
        .as_deref()
        .map(super::short_name)
        .filter(|organization| !organization.is_empty() && *organization != signer.name)
        .map(|organization| format!(" for {organization}"))
        .unwrap_or_default();
    let (title, body) = if account.id == sender.id {
        (
            format!("Sign your copy of {}", request.title),
            sentence(&format!(
                "You sent version {} for signature. Sign it{side}",
                request.version
            )),
        )
    } else {
        (
            format!("Please sign {}", request.title),
            sentence(&format!(
                "{} asks you to sign version {}{side}",
                sender.name, request.version
            )),
        )
    };
    inbox::ops::deliver(
        account.id,
        NewInboxItemDto {
            tone: InboxTone::Info,
            title,
            body: Some(body),
            link: Some(format!("/signatures/{}", signer.id)),
        },
    )
    .await
}

/// (ai) A new account, at sign-up: any open signature request already waiting for its email lands in its inbox, as
/// if it had existed when the request went out.
pub async fn claim_waiting(account: &User) -> laravel::Result<usize> {
    let waiting = waiting_for(account).await?;
    for (signer, request) in &waiting {
        let sender = User::find(request.sent_by)
            .await?
            .ok_or_else(|| laravel::Error::msg("(ai) a request's sender exists (cascade on delete)"))?;
        please_sign(account, signer, request, &sender).await?;
    }
    Ok(waiting.len())
}

pub(super) async fn waiting_for(user: &User) -> laravel::Result<Vec<(Signer, SignatureRequest)>> {
    let mut waiting = Vec::new();
    for signer in Signer::query()
        .filter(Signer::email.eq(user.email.to_lowercase()))
        .filter(Signer::signed_at.is_null())
        .filter(Signer::declined_at.is_null())
        .get()
        .await?
    {
        if let Some(request) = SignatureRequest::find(signer.signature_request_id).await?
            && request.state() == RequestState::Open
        {
            waiting.push((signer, request));
        }
    }

    Ok(waiting)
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

/// (ai) Everyone signed: close the request, add its signature record to the agreement's signing log, email each
/// signer (and the sender) the signed text and the record, and tell the sender.
async fn complete(request: &SignatureRequest, signers: &[Signer]) -> laravel::Result<()> {
    // (ai) Only one request per agreement is open at a time, so two completions can't race for the same place.
    let previous = SignatureRequest::query()
        .filter(SignatureRequest::document_id.eq(request.document_id))
        .filter(SignatureRequest::record_number.is_not_null())
        .order_by(SignatureRequest::record_number.desc())
        .first()
        .await?;
    SignatureRequest::query()
        .filter(SignatureRequest::id.eq(request.id))
        .update()
        .completed_at(laravel::now())
        .record_number(Some(
            previous.as_ref().and_then(|each| each.record_number).unwrap_or(0) + 1,
        ))
        .previous_record_hash(previous.and_then(|each| each.record_hash))
        .await?;
    let request = SignatureRequest::find(request.id)
        .await?
        .ok_or_else(|| laravel::Error::msg("(ai) the request was just updated"))?;
    let [(text_name, text), (record_name, record)] = signed_files(&request)
        .await?
        .ok_or_else(|| laravel::Error::msg("(ai) a completed request has its files"))?;
    // (ai) Kept exactly as sent: later edits to a name or email elsewhere can't change a record people hold.
    let record_hash = hashing::sha256(&record);
    SignatureRequest::query()
        .filter(SignatureRequest::id.eq(request.id))
        .update()
        .record(Some(record.clone()))
        .record_hash(Some(record_hash.clone()))
        .await?;

    let mut recipients: Vec<String> = signers.iter().map(|signer| signer.email.clone()).collect();
    if let Some(sender) = User::find(request.sent_by).await? {
        recipients.push(sender.email.to_lowercase());
    }
    // (ai) Counsel who reviewed it get the executed copy too, as they would be copied on completion elsewhere.
    let reviewers = crate::domains::counterparty::status::reviewer_emails(request.document_id).await?;
    recipients.extend(reviewers.iter().cloned());
    recipients.sort();
    recipients.dedup();
    for email in recipients {
        mail::to(email.as_str())
            .queue(SignedCopyEmail {
                title: request.title.clone(),
                version: request.version.clone(),
                hash: request.content_hash.clone(),
                file_name: text_name.clone(),
                record_name: record_name.clone(),
                record_hash: record_hash.clone(),
                signatures: signers.iter().map(record::summary_line).collect(),
                text: Attachment::from_bytes(text.clone().into_bytes(), text_name.clone()),
                record: Attachment::from_bytes(record.clone().into_bytes(), record_name.clone()),
            })
            .await?;
    }

    // (ai) Signers with an account hear it in the app too, with a link to their signed copy. The sender gets the
    // note below instead, so a sender who also signed isn't told twice.
    for signer in signers {
        let Some(account) = User::first_where(User::email.eq(signer.email.as_str())).await? else {
            continue;
        };
        if account.id == request.sent_by {
            continue;
        }
        inbox::ops::deliver(
            account.id,
            NewInboxItemDto {
                tone: InboxTone::Success,
                title: format!("Everyone signed {}", request.title),
                body: Some(format!(
                    "Version {} is signed by all parties ({}). The signed copy, printout and signature record are available.",
                    request.version,
                    signer_count(signers.len())
                )),
                link: Some(format!("/signatures/{}", signer.id)),
            },
        )
        .await?;
    }

    // (ai) A review asked for before signing finished is moot now: its to-do leaves their inbox.
    for (invitation, email) in crate::domains::counterparty::status::open_reviews(request.document_id).await? {
        if let Some(account) = User::first_where(User::email.eq(email.as_str())).await? {
            inbox::ops::settle_leading_to(account.id, &format!("/review-requests/{invitation}")).await?;
        }
    }
    // (ai) Reviewers with an account (counsel) hear it in the app too; signers and the sender were told above.
    for email in &reviewers {
        if signers.iter().any(|signer| signer.email.eq_ignore_ascii_case(email)) {
            continue;
        }
        let Some(account) = User::first_where(User::email.eq(email.as_str())).await? else {
            continue;
        };
        if account.id == request.sent_by {
            continue;
        }
        inbox::ops::deliver(
            account.id,
            NewInboxItemDto {
                tone: InboxTone::Success,
                title: format!("Everyone signed {}", request.title),
                body: Some(format!(
                    "Version {} is signed by all parties ({}). The signed text and signature record were emailed to you.",
                    request.version,
                    signer_count(signers.len())
                )),
                link: None,
            },
        )
        .await?;
    }

    tell_sender(
        &request,
        InboxTone::Success,
        format!("Everyone signed {}", request.title),
        format!(
            "Version {} is signed by all parties ({}). The signed text and signature record were emailed to every signer.",
            request.version,
            signer_count(signers.len())
        ),
    )
    .await
}

/// (ai) A completed request's two files, as (file name, contents): the signed text, then the signature record.
/// None until everyone has signed.
pub(super) async fn signed_files(request: &SignatureRequest) -> laravel::Result<Option<[(String, String); 2]>> {
    if request.state() != RequestState::Completed {
        return Ok(None);
    }
    let Some(view) = documents::status::view_at(request.document_id, request.version_id).await? else {
        return Ok(None);
    };
    if let Some(record) = &request.record {
        return Ok(Some([
            (record::text_name(request), view.canonical_text),
            (record::record_name(request), record.clone()),
        ]));
    }
    let sender = match User::find(request.sent_by).await? {
        Some(user) => format!("{} ({})", user.name, user.email),
        None => "a former user".to_string(),
    };
    let signers = signers_of(request.id).await?;

    Ok(Some([
        (record::text_name(request), view.canonical_text),
        (record::record_name(request), record::record(request, &sender, &signers)),
    ]))
}

/// (ai) Once someone has signed or declined, their "Please sign" note has been dealt with: file it away.
async fn settle_please_sign(signer: &Signer) -> laravel::Result<()> {
    if let Some(account) = User::first_where(User::email.eq(signer.email.as_str())).await? {
        inbox::ops::settle_leading_to(account.id, &format!("/signatures/{}", signer.id)).await?;
    }

    Ok(())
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

/// (ai) "1 signer", "2 signers": a count that reads right after "all parties".
fn signer_count(count: usize) -> String {
    if count == 1 {
        "1 signer".to_string()
    } else {
        format!("{count} signers")
    }
}

/// (ai) The party's "<Party> Notice Address" on the published Cover Page: Some(value or None when blank) if the
/// field exists, None if it doesn't.
fn cover_notice(published: &documents::DocumentViewDto, party: &str) -> Option<Option<String>> {
    let heading = format!("{party} Notice Address");
    published
        .sections
        .iter()
        .find(|section| {
            section.kind == documents::blocks::BlockKind::Field && section.heading.as_deref() == Some(heading.as_str())
        })
        .map(|section| Some(section.text.trim().to_string()).filter(|text| !text.is_empty()))
}
