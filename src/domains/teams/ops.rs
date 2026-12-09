use laravel::db;
use laravel::mail;
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::url;

use super::mail::{AddedToTeamEmail, TeamInvitationEmail};
use super::models::{Team, TeamInvitation, TeamMember};
use super::{InviteOutcomeDto, TeamDto, TeamRole, status};
use crate::domains::inbox::{self, InboxTone, NewInboxItemDto};
use crate::models::User;

/// (ai) Creates a team owned by the user and makes it their current team.
pub async fn create_team(owner: &mut User, name: &str, personal: bool) -> laravel::Result<TeamDto> {
    db::transaction(async |_| {
        let team = create!(Team {
            name,
            personal,
            owner_id: owner.id,
        })
        .await?;
        create!(TeamMember {
            team_id: team.id,
            user_id: owner.id,
            role: TeamRole::Owner,
        })
        .await?;
        update!(owner {
            current_team_id: team.id
        })
        .await?;

        Ok(TeamDto {
            id: team.id,
            name: team.name,
            personal: team.personal,
            role: TeamRole::Owner,
        })
    })
    .await
}

/// (ai) Adds someone who already has an account (with an email and an inbox note); otherwise keeps an invitation
/// for when they sign up and emails the address to say so.
pub async fn invite(team_id: Uuid, inviter: &User, email: &str, role: TeamRole) -> laravel::Result<InviteOutcomeDto> {
    let email = email.trim().to_lowercase();
    let team_name = Team::find(team_id).await?.map(|team| team.name).unwrap_or_default();

    if let Some(user) = User::first_where(User::email.eq(email.as_str())).await? {
        if status::role_in(&user, team_id).await?.is_some() {
            return Ok(InviteOutcomeDto::AlreadyMember);
        }
        create!(TeamMember {
            team_id,
            user_id: user.id,
            role,
        })
        .await?;
        tell_new_member(&user, &inviter.name, team_id, &team_name).await?;
        mail::to(&user)
            .queue(AddedToTeamEmail {
                inviter: inviter.name.clone(),
                team: team_name,
                url: url::to(&format!("/teams/{team_id}")),
            })
            .await?;
        return Ok(InviteOutcomeDto::Joined);
    }

    let pending = TeamInvitation::query()
        .filter(TeamInvitation::team_id.eq(team_id))
        .filter(TeamInvitation::email.eq(email.as_str()))
        .first()
        .await?;
    if pending.is_none() {
        create!(TeamInvitation {
            team_id,
            email: email.as_str(),
            role,
            invited_by: inviter.id,
        })
        .await?;
        mail::to(email.as_str())
            .queue(TeamInvitationEmail {
                inviter: inviter.name.clone(),
                team: team_name,
                app: laravel::config().app.name.clone(),
                url: url::to("/register"),
            })
            .await?;
    }

    Ok(InviteOutcomeDto::Invited)
}

/// (ai) Turns every invitation waiting for this user's email into a membership.
/// Returns the teams joined, oldest invitation first.
pub async fn claim_invitations(user: &User) -> laravel::Result<Vec<Uuid>> {
    let invitations = TeamInvitation::query()
        .filter(TeamInvitation::email.eq(user.email.to_lowercase()))
        .get()
        .await?;
    let claimed: Vec<Uuid> = invitations.iter().map(|invitation| invitation.team_id).collect();

    for invitation in invitations {
        if status::role_in(user, invitation.team_id).await?.is_none() {
            create!(TeamMember {
                team_id: invitation.team_id,
                user_id: user.id,
                role: invitation.role,
            })
            .await?;
            let inviter = User::find(invitation.invited_by).await?.map(|inviter| inviter.name);
            let team = Team::find(invitation.team_id).await?.map(|team| team.name);
            tell_new_member(
                user,
                inviter.as_deref().unwrap_or("Someone"),
                invitation.team_id,
                team.as_deref().unwrap_or("a team"),
            )
            .await?;
        }
        invitation.delete().await?;
    }

    Ok(claimed)
}

/// (ai) Switches the user's current team. False when they are not a member of it.
pub async fn switch_to(user: &mut User, team_id: Uuid) -> laravel::Result<bool> {
    if status::role_in(user, team_id).await?.is_none() {
        return Ok(false);
    }
    update!(user {
        current_team_id: team_id
    })
    .await?;

    Ok(true)
}

/// (ai) Removes a member. The owner cannot be removed, so a team always has one.
pub async fn remove_member(team_id: Uuid, user_id: i64) -> laravel::Result<bool> {
    let Some(membership) = TeamMember::query()
        .filter(TeamMember::team_id.eq(team_id))
        .filter(TeamMember::user_id.eq(user_id))
        .first()
        .await?
    else {
        return Ok(false);
    };
    if membership.role == TeamRole::Owner {
        return Ok(false);
    }
    membership.delete().await?;

    Ok(true)
}

pub async fn cancel_invitation(team_id: Uuid, invitation_id: Uuid) -> laravel::Result<()> {
    TeamInvitation::query()
        .filter(TeamInvitation::team_id.eq(team_id))
        .filter(TeamInvitation::id.eq(invitation_id))
        .delete()
        .await?;

    Ok(())
}

/// (ai) The inbox note a person gets when they join a team, however they joined.
async fn tell_new_member(user: &User, inviter: &str, team_id: Uuid, team: &str) -> laravel::Result<()> {
    inbox::ops::deliver(
        user.id,
        NewInboxItemDto {
            tone: InboxTone::Success,
            title: format!("{inviter} added you to {team}"),
            body: Some("You can now read, review and edit its agreements.".to_string()),
            link: Some(format!("/teams/{team_id}")),
        },
    )
    .await
}
