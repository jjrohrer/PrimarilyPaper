//! (ai) An agreement's counterparty review page (`/agreements/{id}/review-invitations`): invite the other side to
//! review the newest published version, and follow who has read it and answered.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{NewInvitationDto, ops, status};
use crate::domains::{documents, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvitation {
    #[validate(required, max_length(200))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(max_length(200))]
    organization: Option<String>,
    #[validate(max_length(2000))]
    message: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>, Params(agreement): Params<Uuid>) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let review = status::page(team, agreement).await?.or_abort(404)?;

    Ok(inertia::render("domains/counterparty/Index", props! { review }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<NewInvitation>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    let invitation = NewInvitationDto {
        name: form.name,
        email: form.email,
        organization: form.organization,
        message: form.message,
    };
    let message = match ops::invite(team, agreement, &user, invitation).await?.or_abort(404)? {
        Ok(_) => "Sent. They have an email with a link to read it and respond.".to_string(),
        Err(refusal) => refusal.to_string(),
    };

    Ok(Redirect::back().with("status", message))
}

async fn member_team(user: &User, agreement: Uuid) -> laravel::Result<Uuid> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(user, team).await?.or_abort(404)?;

    Ok(team)
}
