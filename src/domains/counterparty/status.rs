use laravel::str::Uuid;

use super::models::ReviewInvitation;
use super::{
    ChangesSinceDto, DecisionDto, InvitationDto, NoteDto, Outcome, ResponseDto, ReviewPageDto, ReviewWaitingDto,
    ReviewerKey, ReviewerViewDto, SignatoryDto, SinceReviewDto,
};
use crate::domains::documents::diff::Change;
use crate::domains::suggestions::SuggestionStatus;
use crate::domains::{documents, hashing, suggestions, templates};
use crate::models::User;

/// (ai) An agreement's counterparty review page; None when the agreement is missing or another team's.
pub async fn page(team_id: Uuid, document_id: Uuid) -> laravel::Result<Option<ReviewPageDto>> {
    let Some(current) = documents::status::current_in_team(team_id, document_id).await? else {
        return Ok(None);
    };
    let sendable = documents::status::published_in_team(team_id, document_id)
        .await?
        .map(|published| {
            published
                .version
                .strip_suffix(".0")
                .unwrap_or(&published.version)
                .to_string()
        });

    let mut invitations = Vec::new();
    for invitation in ReviewInvitation::query()
        .filter(ReviewInvitation::document_id.eq(document_id))
        .order_by(ReviewInvitation::created_at.desc())
        .get()
        .await?
    {
        let invited_by = User::find(invitation.invited_by)
            .await?
            .map(|user| user.name)
            .unwrap_or_default();
        let decisions = decisions(team_id, document_id, invitation.cluster_id).await?;
        let newer_version = sendable.clone().filter(|newest| *newest != invitation.version);
        let can_remind = invitation.remindable();
        invitations.push(InvitationDto {
            declined_at: invitation.declined_at,
            advisor: invitation.advisor,
            by_link: invitation.by_link,
            can_remind,
            reminded_at: invitation.reminded_at,
            reminders: invitation.reminders,
            withdrawn_at: invitation.withdrawn_at,
            decisions,
            update_sent_at: invitation.update_sent_at,
            newer_version,
            id: invitation.id,
            name: invitation.name,
            email: invitation.email,
            organization: invitation.organization,
            version: invitation.version,
            invited_by,
            sent_at: invitation.created_at,
            viewed_at: invitation.viewed_at,
            responded_at: invitation.responded_at,
            ready_to_sign: invitation.ready_to_sign,
            proposals: invitation.proposals,
            response: invitation.response,
        });
    }

    Ok(Some(ReviewPageDto {
        signed_version: crate::domains::signing::status::signed_version(current.id).await?,
        id: current.id,
        title: current.title,
        sendable,
        invitations,
    }))
}

/// (ai) The invitation this agreement already has for this email, if it wasn't withdrawn: asking the same person
/// again continues it (an update) rather than starting a second, separate request.
pub async fn existing(team_id: Uuid, document_id: Uuid, email: &str) -> laravel::Result<Option<Uuid>> {
    Ok(ReviewInvitation::query()
        .filter(ReviewInvitation::team_id.eq(team_id))
        .filter(ReviewInvitation::document_id.eq(document_id))
        .filter(ReviewInvitation::email.eq(email.trim().to_lowercase()))
        .filter(ReviewInvitation::withdrawn_at.is_null())
        .order_by(ReviewInvitation::created_at.desc())
        .first()
        .await?
        .map(|invitation| invitation.id))
}

/// (ai) What someone asked to sign `version_id` should know from their review of this agreement: None when they never
/// answered a review of it, or nothing changed and nothing was decided since.
pub async fn since_review(document_id: Uuid, email: &str, version_id: Uuid) -> laravel::Result<Option<SinceReviewDto>> {
    let Some(invitation) = ReviewInvitation::query()
        .filter(ReviewInvitation::document_id.eq(document_id))
        .filter(ReviewInvitation::email.eq(email.trim().to_lowercase()))
        .filter(ReviewInvitation::reviewed_version_id.is_not_null())
        // (ai) The sender's advisor answers for the sender, so their review isn't the signer's.
        .filter(ReviewInvitation::advisor.eq(false))
        .order_by(ReviewInvitation::created_at.desc())
        .first()
        .await?
    else {
        return Ok(None);
    };
    let (Some(reviewed), Some(since)) = (invitation.reviewed_version_id, invitation.reviewed_version.clone()) else {
        return Ok(None);
    };
    let changes = if reviewed == version_id {
        Vec::new()
    } else {
        match (
            documents::status::blocks_at(reviewed).await?,
            documents::status::blocks_at(version_id).await?,
        ) {
            (Some(older), Some(newer)) => documents::changes::between(&older, &newer),
            _ => Vec::new(),
        }
    };
    let decisions = decisions(invitation.team_id, invitation.document_id, invitation.cluster_id).await?;
    if changes.is_empty() && decisions.is_empty() {
        return Ok(None);
    }
    let version_notes = if reviewed == version_id {
        Vec::new()
    } else {
        documents::status::version_notes_between(document_id, reviewed, version_id).await?
    };
    Ok(Some(SinceReviewDto {
        since,
        changes,
        version_notes,
        decisions,
        review_url: Some(format!("/review-requests/{}", invitation.id)),
    }))
}

/// (ai) Every review request sent to this person's email, newest first, with where it stands.
pub async fn shared_with(user: &User) -> laravel::Result<Vec<super::SharedDto>> {
    let mut shared = Vec::new();
    for invitation in ReviewInvitation::query()
        .filter(ReviewInvitation::email.eq(user.email.to_lowercase()))
        .order_by(ReviewInvitation::created_at.desc())
        .get()
        .await?
    {
        let sent_by = User::find(invitation.invited_by)
            .await?
            .map(|user| user.name)
            .unwrap_or_default();
        let signed = crate::domains::signing::status::signed_version(invitation.document_id).await?;
        let state = if let Some(version) = signed {
            format!("Signed by all parties (version {version})")
        } else if invitation.withdrawn_at.is_some() {
            "Review withdrawn".to_string()
        } else if invitation.declined_at.is_some() {
            "You said you won't proceed".to_string()
        } else if invitation.responded_at.is_some() && invitation.proposals > 0 {
            format!(
                "You proposed {} change{}",
                invitation.proposals,
                if invitation.proposals == 1 { "" } else { "s" }
            )
        } else if invitation.responded_at.is_some() && invitation.advisor {
            "You answered with a note".to_string()
        } else if invitation.responded_at.is_some() {
            "You said it's ready to sign".to_string()
        } else {
            "Waiting for your review".to_string()
        };
        shared.push(super::SharedDto {
            document_id: invitation.document_id,
            link: format!("/review-requests/{}", invitation.id),
            at: invitation.update_sent_at.unwrap_or(invitation.created_at),
            title: invitation.title,
            version: invitation.version,
            sent_by,
            state,
        });
    }
    Ok(shared)
}

/// (ai) This agreement's review invitations that weren't withdrawn, as (id, email): once everyone has signed, their
/// "please review" to-dos are settled.
pub async fn open_reviews(document_id: Uuid) -> laravel::Result<Vec<(Uuid, String)>> {
    Ok(ReviewInvitation::query()
        .filter(ReviewInvitation::document_id.eq(document_id))
        .filter(ReviewInvitation::withdrawn_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|invitation| (invitation.id, invitation.email.to_lowercase()))
        .collect())
}

/// (ai) Everyone asked to review this agreement whose request wasn't withdrawn (counsel, usually): they get the
/// executed copy when everyone has signed.
pub async fn reviewer_emails(document_id: Uuid) -> laravel::Result<Vec<String>> {
    let mut emails: Vec<String> = ReviewInvitation::query()
        .filter(ReviewInvitation::document_id.eq(document_id))
        .filter(ReviewInvitation::withdrawn_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|invitation| invitation.email.to_lowercase())
        .collect();
    emails.sort();
    emails.dedup();
    Ok(emails)
}

/// (ai) Invitations to review sent to this person's email, on any team, that they haven't answered and that weren't
/// withdrawn, oldest first.
pub async fn waiting_for(user: &User) -> laravel::Result<Vec<ReviewWaitingDto>> {
    let mut waiting = Vec::new();
    for invitation in ReviewInvitation::query()
        .filter(ReviewInvitation::email.eq(user.email.to_lowercase()))
        .filter(ReviewInvitation::responded_at.is_null())
        .filter(ReviewInvitation::withdrawn_at.is_null())
        .order_by(ReviewInvitation::created_at.asc())
        .get()
        .await?
    {
        let sent_by = User::find(invitation.invited_by)
            .await?
            .map(|user| user.name)
            .unwrap_or_default();
        waiting.push(ReviewWaitingDto {
            advisor: invitation.advisor,
            invitation_id: invitation.id,
            document_id: invitation.document_id,
            title: invitation.title,
            version: invitation.version,
            sent_by,
        });
    }

    Ok(waiting)
}

/// (ai) What the other side sees behind their link; None when the link is unknown.
pub async fn for_reviewer(key: ReviewerKey<'_>) -> laravel::Result<Option<ReviewerViewDto>> {
    let Some(invitation) = find(key).await? else {
        return Ok(None);
    };
    let action = match key {
        ReviewerKey::Token(token) => format!("/review/{token}"),
        ReviewerKey::Account(_, id) => format!("/review-requests/{id}"),
    };
    let sent_by = User::find(invitation.invited_by)
        .await?
        .map(|user| user.name)
        .unwrap_or_default();
    if invitation.withdrawn_at.is_some() {
        return Ok(Some(ReviewerViewDto {
            action,
            title: invitation.title,
            version: invitation.version,
            sent_by,
            message: None,
            standard: None,
            sections: Vec::new(),
            fingerprint: hashing::fingerprint(&invitation.content_hash),
            responded: None,
            decisions: Vec::new(),
            withdrawn_at: invitation.withdrawn_at,
            notes: Vec::new(),
            changes_since: None,
            standard_check: None,
            signatory: SignatoryDto::default(),
            signed: false,
            draft: None,
            draft_saved_at: None,
            newer_version: None,
            advisor: invitation.advisor,
            declined_at: None,
            declined_reason: None,
        }));
    }
    // (ai) They walked away: the page shows that and their reason, not the text to review.
    if invitation.declined_at.is_some() {
        return Ok(Some(ReviewerViewDto {
            action,
            title: invitation.title,
            version: invitation.version,
            sent_by,
            message: None,
            standard: None,
            sections: Vec::new(),
            fingerprint: hashing::fingerprint(&invitation.content_hash),
            responded: None,
            decisions: Vec::new(),
            withdrawn_at: None,
            notes: Vec::new(),
            changes_since: None,
            standard_check: None,
            signatory: SignatoryDto::default(),
            signed: false,
            draft: None,
            draft_saved_at: None,
            newer_version: None,
            advisor: invitation.advisor,
            declined_at: invitation.declined_at,
            declined_reason: invitation.response,
        }));
    }
    let Some(view) = documents::status::view_at(invitation.document_id, invitation.version_id).await? else {
        return Ok(None);
    };

    let decisions = decisions(invitation.team_id, invitation.document_id, invitation.cluster_id).await?;
    let notes = notes(invitation.team_id, invitation.document_id, invitation.cluster_id).await?;
    // (ai) Since the version they last answered on, or else the one they last opened (lawyer round 4, item 7).
    let baseline = match (&invitation.reviewed_version_id, &invitation.reviewed_version) {
        (Some(id), Some(number)) => (Some(*id), Some(number.clone())),
        _ => (
            invitation.earlier_opened_version_id,
            invitation.earlier_opened_version.clone(),
        ),
    };
    let changes_since = match (&baseline.0, &baseline.1) {
        (Some(reviewed), Some(since)) if *reviewed != invitation.version_id => {
            match (
                documents::status::blocks_at(*reviewed).await?,
                documents::status::blocks_at(invitation.version_id).await?,
            ) {
                (Some(older), Some(newer)) => Some(ChangesSinceDto {
                    since: since.clone(),
                    changes: documents::changes::between(&older, &newer),
                    notes: documents::status::version_notes_between(
                        invitation.document_id,
                        *reviewed,
                        invitation.version_id,
                    )
                    .await?,
                }),
                _ => None,
            }
        }
        _ => None,
    };

    let standard_check = templates::status::check_standard(view.standard.as_deref(), &view.canonical_text)?;
    let signatory = match (&invitation.signatory_name, &invitation.signatory_email) {
        (Some(name), Some(email)) => SignatoryDto {
            name: name.clone(),
            email: email.clone(),
            title: invitation.signatory_title.clone(),
        },
        _ => SignatoryDto {
            name: invitation.name.clone(),
            email: invitation.email.clone(),
            title: None,
        },
    };
    let signed = crate::domains::signing::status::signed_version(invitation.document_id)
        .await?
        .is_some_and(|signed| signed == invitation.version);
    let newer_version = newer_than(&invitation)
        .await?
        .map(|published| short(&published.version));
    Ok(Some(ReviewerViewDto {
        declined_at: None,
        declined_reason: None,
        advisor: invitation.advisor,
        newer_version,
        signed,
        signatory,
        draft: invitation.draft.map(|draft| draft.0),
        draft_saved_at: invitation.draft_saved_at,
        decisions,
        notes,
        changes_since,
        standard_check,
        withdrawn_at: None,
        action,
        title: invitation.title,
        version: invitation.version,
        sent_by,
        message: invitation.message,
        standard: view.standard,
        fingerprint: hashing::fingerprint_of(&invitation.content_hash, &view.canonical_text),
        sections: view.sections,
        responded: invitation.responded_at.map(|responded_at| ResponseDto {
            responded_at,
            ready_to_sign: invitation.ready_to_sign,
            proposals: invitation.proposals,
            response: invitation.response,
        }),
    }))
}

/// (ai) An invitation by emailed link, or by signed-in account: an account reaches it only when its (verified) email
/// is the one invited, exactly as if the email had been opened.
/// (ai) The agreement and version a reviewer's link or account page shows, and that page's address; None when the
/// key finds nothing or the request was withdrawn.
pub async fn reviewer_document(key: ReviewerKey<'_>) -> laravel::Result<Option<(Uuid, Uuid, String)>> {
    let action = match key {
        ReviewerKey::Token(token) => format!("/review/{token}"),
        ReviewerKey::Account(_, id) => format!("/review-requests/{id}"),
    };
    Ok(find(key)
        .await?
        .filter(|invitation| invitation.withdrawn_at.is_none())
        .map(|invitation| (invitation.document_id, invitation.version_id, action)))
}

pub(super) async fn find(key: ReviewerKey<'_>) -> laravel::Result<Option<ReviewInvitation>> {
    match key {
        ReviewerKey::Token(token) => {
            // (ai) An advisor works only from their account: a link token never opens their request.
            ReviewInvitation::query()
                .filter(ReviewInvitation::token_hash.eq(hashing::sha256(token)))
                .filter(ReviewInvitation::advisor.eq(false))
                .first()
                .await
        }
        ReviewerKey::Account(user, id) => {
            ReviewInvitation::query()
                .filter(ReviewInvitation::id.eq(id))
                .filter(ReviewInvitation::email.eq(user.email.to_lowercase()))
                .first()
                .await
        }
    }
}

/// (ai) What became of each proposal in the cluster their answer became, in the order they made them.
/// (ai) The comments on the cluster their latest proposals became, oldest first.
pub(super) async fn notes(team_id: Uuid, document_id: Uuid, cluster_id: Option<Uuid>) -> laravel::Result<Vec<NoteDto>> {
    let Some(cluster_id) = cluster_id else {
        return Ok(Vec::new());
    };
    let Some((_, clusters)) = suggestions::status::for_document(team_id, document_id).await? else {
        return Ok(Vec::new());
    };
    Ok(clusters
        .into_iter()
        .find(|cluster| cluster.id == cluster_id)
        .map(|cluster| {
            cluster
                .comments
                .into_iter()
                .map(|comment| NoteDto {
                    author: comment.author,
                    body: comment.body,
                    created_at: comment.created_at,
                })
                .collect()
        })
        .unwrap_or_default())
}

pub(super) async fn decisions(
    team_id: Uuid,
    document_id: Uuid,
    cluster_id: Option<Uuid>,
) -> laravel::Result<Vec<DecisionDto>> {
    let Some(cluster_id) = cluster_id else {
        return Ok(Vec::new());
    };
    let Some((_, clusters)) = suggestions::status::for_document(team_id, document_id).await? else {
        return Ok(Vec::new());
    };
    // (ai) Each section as the newest published version has it, and as the latest draft has it, to judge what
    // really became of each proposal.
    let sections = |view: Option<documents::DocumentViewDto>| -> std::collections::HashMap<String, String> {
        view.map(|view| {
            view.sections
                .into_iter()
                .map(|section| (section.id, section.text))
                .collect()
        })
        .unwrap_or_default()
    };
    let published = sections(documents::status::published_in_team(team_id, document_id).await?);
    let latest = sections(documents::status::current_in_team(team_id, document_id).await?);

    Ok(clusters
        .into_iter()
        .find(|cluster| cluster.id == cluster_id)
        .map(|cluster| {
            cluster
                .suggestions
                .into_iter()
                .map(|suggestion| {
                    let text = documents::diff::text_of(&suggestion.words, |change| change != Change::Removed);
                    let reword = suggestion.kind == "reword";
                    let in_published = published.get(&suggestion.section_id);
                    let reads_as_proposed = |map: &std::collections::HashMap<String, String>| {
                        map.get(&suggestion.section_id)
                            .is_some_and(|now| words(now) == words(&text))
                    };
                    let outcome = match suggestion.status {
                        SuggestionStatus::Open => Outcome::Open,
                        SuggestionStatus::Accepted if !reword || reads_as_proposed(&published) => Outcome::Accepted,
                        // (ai) Accepted into a draft not yet published: say so, so they don't expect it in the
                        // newest version (a lawyer asked).
                        SuggestionStatus::Accepted if reads_as_proposed(&latest) => Outcome::AcceptedNotPublished,
                        SuggestionStatus::Accepted if in_published.is_some() => Outcome::AcceptedWithChanges,
                        SuggestionStatus::Accepted => Outcome::Accepted,
                        _ if reword && reads_as_proposed(&published) => Outcome::Adopted,
                        SuggestionStatus::Superseded => Outcome::Overtaken,
                        _ => Outcome::NotAccepted,
                    };
                    DecisionDto {
                        section: suggestion.section.unwrap_or(suggestion.section_id.clone()),
                        // (ai) Where the published text isn't what they proposed, they see what it says instead.
                        published_text: (outcome == Outcome::AcceptedWithChanges)
                            .then(|| in_published.cloned())
                            .flatten(),
                        text,
                        reason: suggestion.rationale,
                        answer: matches!(outcome, Outcome::NotAccepted | Outcome::Overtaken)
                            .then_some(suggestion.decision_reason)
                            .flatten(),
                        status: suggestion.status,
                        outcome,
                    }
                })
                .collect()
        })
        .unwrap_or_default())
}

/// (ai) Text compared word by word, so spacing and line breaks don't count as a change.
fn words(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}

/// (ai) The version a reviewer is on and the newer one published since, when there is one.
pub(super) async fn stale(key: ReviewerKey<'_>) -> laravel::Result<Option<(String, String)>> {
    let Some(invitation) = find(key).await? else {
        return Ok(None);
    };
    Ok(newer_than(&invitation)
        .await?
        .map(|newest| (invitation.version.clone(), short(&newest.version))))
}

/// (ai) The newest published version, when it isn't the one this invitation is on.
pub(super) async fn newer_than(invitation: &ReviewInvitation) -> laravel::Result<Option<documents::DocumentViewDto>> {
    Ok(
        documents::status::published_in_team(invitation.team_id, invitation.document_id)
            .await?
            .filter(|published| published.version_id != invitation.version_id),
    )
}

pub(super) fn short(number: &str) -> String {
    number.strip_suffix(".0").unwrap_or(number).to_string()
}

/// (ai) The signer a reviewer of this agreement named most recently, with their organization, for the sender's
/// signer form. None when no reviewer named one.
pub async fn named_signatory(document_id: Uuid) -> laravel::Result<Option<(SignatoryDto, Option<String>)>> {
    Ok(ReviewInvitation::query()
        .filter(ReviewInvitation::document_id.eq(document_id))
        .filter(ReviewInvitation::withdrawn_at.is_null())
        .filter(ReviewInvitation::signatory_email.is_not_null())
        // (ai) Only from an answer that said it's ready to sign: earlier answers stored the reviewer as signer
        // even when they only proposed changes.
        .filter(ReviewInvitation::ready_to_sign.eq(true))
        .order_by(ReviewInvitation::responded_at.desc())
        .first()
        .await?
        .and_then(|invitation| {
            Some((
                SignatoryDto {
                    name: invitation.signatory_name?,
                    email: invitation.signatory_email?,
                    title: invitation.signatory_title,
                },
                invitation.organization,
            ))
        }))
}
