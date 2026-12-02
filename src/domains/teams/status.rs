use laravel::str::Uuid;

use super::models::{Team, TeamInvitation, TeamMember};
use super::{InvitationDto, MemberDto, TeamDto, TeamRole};
use crate::models::User;

pub async fn teams_of(user: &User) -> laravel::Result<Vec<TeamDto>> {
    let memberships = TeamMember::query()
        .filter(TeamMember::user_id.eq(user.id))
        .get()
        .await?;
    let mut teams = Vec::with_capacity(memberships.len());

    for membership in memberships {
        if let Some(team) = Team::find(membership.team_id).await? {
            teams.push(dto(team, membership.role));
        }
    }
    teams.sort_by(|a, b| b.personal.cmp(&a.personal).then(a.name.cmp(&b.name)));

    Ok(teams)
}

/// (ai) The team the user is working in, or their first team when the stored choice is gone.
pub async fn current_team(user: &User) -> laravel::Result<Option<TeamDto>> {
    let teams = teams_of(user).await?;
    let chosen = user
        .current_team_id
        .and_then(|id| teams.iter().find(|team| team.id == id).cloned());

    Ok(chosen.or_else(|| teams.into_iter().next()))
}

pub async fn role_in(user: &User, team_id: Uuid) -> laravel::Result<Option<TeamRole>> {
    Ok(TeamMember::query()
        .filter(TeamMember::team_id.eq(team_id))
        .filter(TeamMember::user_id.eq(user.id))
        .first()
        .await?
        .map(|membership| membership.role))
}

pub async fn team_of(user: &User, team_id: Uuid) -> laravel::Result<Option<TeamDto>> {
    let Some(role) = role_in(user, team_id).await? else {
        return Ok(None);
    };

    Ok(Team::find(team_id).await?.map(|team| dto(team, role)))
}

pub async fn members(team_id: Uuid) -> laravel::Result<Vec<MemberDto>> {
    let memberships = TeamMember::query()
        .filter(TeamMember::team_id.eq(team_id))
        .get()
        .await?;
    let mut members = Vec::with_capacity(memberships.len());

    for membership in memberships {
        if let Some(user) = User::find(membership.user_id).await? {
            members.push(MemberDto {
                user_id: user.id,
                name: user.name,
                email: user.email,
                role: membership.role,
            });
        }
    }

    Ok(members)
}

pub async fn invitations(team_id: Uuid) -> laravel::Result<Vec<InvitationDto>> {
    let invitations = TeamInvitation::query()
        .filter(TeamInvitation::team_id.eq(team_id))
        .get()
        .await?;

    Ok(invitations
        .into_iter()
        .map(|invitation| InvitationDto {
            id: invitation.id,
            email: invitation.email,
            role: invitation.role,
        })
        .collect())
}

fn dto(team: Team, role: TeamRole) -> TeamDto {
    TeamDto {
        id: team.id,
        name: team.name,
        personal: team.personal,
        role,
    }
}
