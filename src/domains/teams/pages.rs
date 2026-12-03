use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{InviteOutcomeDto, TeamRole, ops, status};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewTeam {
    #[validate(required, max_length(100))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewMember {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    role: TeamRole,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let teams = status::teams_of(&user).await?;

    Ok(inertia::render("domains/teams/Index", props! { teams }))
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<NewTeam>,
) -> laravel::Result<Redirect> {
    let team = ops::create_team(&mut user, form.name.trim(), false).await?;

    Ok(redirect!(show, team.id).with("status", format!("Created {} and switched to it.", team.name)))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(team): Params<Uuid>) -> laravel::Result<Page> {
    let team = status::team_of(&user, team).await?.or_abort(404)?;
    let members = status::members(team.id).await?;
    let invitations = status::invitations(team.id).await?;

    Ok(inertia::render(
        "domains/teams/Show",
        props! { team, members, invitations },
    ))
}

/// (ai) The "Switch team" page; the teams themselves come with every page (shared props).
pub async fn switcher() -> Page {
    inertia::render("domains/teams/Switch", props! {})
}

pub async fn switch(
    Authenticated(mut user): Authenticated<User>,
    Params(team): Params<Uuid>,
) -> laravel::Result<Redirect> {
    if !ops::switch_to(&mut user, team).await? {
        return Err(laravel::abort(404));
    }

    Ok(Redirect::back())
}

pub async fn invite(
    Authenticated(user): Authenticated<User>,
    Params(team): Params<Uuid>,
    Valid(form): Valid<NewMember>,
) -> laravel::Result<Redirect> {
    require_owner(&user, team).await?;

    let message = match ops::invite(team, &user, &form.email, form.role).await? {
        InviteOutcomeDto::Joined => format!("{} joined the team.", form.email),
        InviteOutcomeDto::Invited => format!("{} will join when they sign up.", form.email),
        InviteOutcomeDto::AlreadyMember => format!("{} is already a member.", form.email),
    };

    Ok(Redirect::back().with("status", message))
}

pub async fn remove(
    Authenticated(user): Authenticated<User>,
    Params((team, member)): Params<(Uuid, i64)>,
) -> laravel::Result<Redirect> {
    require_owner(&user, team).await?;
    ops::remove_member(team, member).await?;

    Ok(Redirect::back())
}

pub async fn cancel_invitation(
    Authenticated(user): Authenticated<User>,
    Params((team, invitation)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Redirect> {
    require_owner(&user, team).await?;
    ops::cancel_invitation(team, invitation).await?;

    Ok(Redirect::back())
}

async fn require_owner(user: &User, team: Uuid) -> laravel::Result<()> {
    match status::role_in(user, team).await? {
        Some(TeamRole::Owner) => Ok(()),
        Some(TeamRole::Member) => Err(laravel::abort(403)),
        None => Err(laravel::abort(404)),
    }
}
