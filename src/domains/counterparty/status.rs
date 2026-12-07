use laravel::str::Uuid;

use super::models::ReviewInvitation;
use super::{InvitationDto, ResponseDto, ReviewPageDto, ReviewerViewDto};
use crate::domains::{documents, hashing};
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
        invitations.push(InvitationDto {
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

/// (ai) What the other side sees behind their link; None when the link is unknown.
pub async fn for_reviewer(token: &str) -> laravel::Result<Option<ReviewerViewDto>> {
    let Some(invitation) = find(token).await? else {
        return Ok(None);
    };
    let Some(view) = documents::status::view_at(invitation.document_id, invitation.version_id).await? else {
        return Ok(None);
    };
    let sent_by = User::find(invitation.invited_by)
        .await?
        .map(|user| user.name)
        .unwrap_or_default();

    Ok(Some(ReviewerViewDto {
        action: format!("/review/{token}"),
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

pub(super) async fn find(token: &str) -> laravel::Result<Option<ReviewInvitation>> {
    ReviewInvitation::first_where(ReviewInvitation::token_hash.eq(hashing::sha256(token))).await
}
