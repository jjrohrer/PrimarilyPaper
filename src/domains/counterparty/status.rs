use laravel::str::Uuid;

use super::models::ReviewInvitation;
use super::{DecisionDto, InvitationDto, ResponseDto, ReviewPageDto, ReviewWaitingDto, ReviewerKey, ReviewerViewDto};
use crate::domains::documents::diff::Change;
use crate::domains::{documents, hashing, suggestions};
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
        id: current.id,
        title: current.title,
        sendable,
        invitations,
    }))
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
            invitation_id: invitation.id,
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
        }));
    }
    let Some(view) = documents::status::view_at(invitation.document_id, invitation.version_id).await? else {
        return Ok(None);
    };

    let decisions = decisions(invitation.team_id, invitation.document_id, invitation.cluster_id).await?;

    Ok(Some(ReviewerViewDto {
        decisions,
        withdrawn_at: None,
        action,
        title: invitation.title,
        version: invitation.version,
        sent_by,
        message: invitation.message,
        standard: view.standard,
        sections: view.sections,
        fingerprint: hashing::fingerprint(&invitation.content_hash),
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
pub(super) async fn find(key: ReviewerKey<'_>) -> laravel::Result<Option<ReviewInvitation>> {
    match key {
        ReviewerKey::Token(token) => {
            ReviewInvitation::first_where(ReviewInvitation::token_hash.eq(hashing::sha256(token))).await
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

    Ok(clusters
        .into_iter()
        .find(|cluster| cluster.id == cluster_id)
        .map(|cluster| {
            cluster
                .suggestions
                .into_iter()
                .map(|suggestion| DecisionDto {
                    section: suggestion.section.unwrap_or(suggestion.section_id),
                    text: suggestion
                        .words
                        .iter()
                        .filter(|word| word.change != Change::Removed)
                        .map(|word| word.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                    reason: suggestion.rationale,
                    status: suggestion.status,
                })
                .collect()
        })
        .unwrap_or_default())
}

pub(super) fn short(number: &str) -> String {
    number.strip_suffix(".0").unwrap_or(number).to_string()
}
