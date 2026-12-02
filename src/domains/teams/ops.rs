use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;

use super::models::{Team, TeamInvitation, TeamMember};
use super::{InviteOutcomeDto, TeamDto, TeamRole, status};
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

/// (ai) Adds someone who already has an account; otherwise keeps an invitation for when they sign up.
pub async fn invite(team_id: Uuid, inviter: &User, email: &str, role: TeamRole) -> laravel::Result<InviteOutcomeDto> {
    let email = email.trim().to_lowercase();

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
    }

    Ok(InviteOutcomeDto::Invited)
}

/// (ai) Turns every invitation waiting for this user's email into a membership.
pub async fn claim_invitations(user: &User) -> laravel::Result<usize> {
    let invitations = TeamInvitation::query()
        .filter(TeamInvitation::email.eq(user.email.to_lowercase()))
        .get()
        .await?;
    let claimed = invitations.len();

    for invitation in invitations {
        if status::role_in(user, invitation.team_id).await?.is_none() {
            create!(TeamMember {
                team_id: invitation.team_id,
                user_id: user.id,
                role: invitation.role,
            })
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
