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
    /// (ai) "link": the sender shares the review link themselves, so no email address is needed.
    #[validate(one_of("email", "link"))]
    delivery: Option<String>,
    #[transform(lowercase)]
    #[validate(required_unless(delivery, "link"), email, max_length(255))]
    email: Option<String>,
    #[validate(max_length(200))]
    organization: Option<String>,
    #[validate(max_length(2000))]
    message: Option<String>,
    #[serde(default)]
    advisor: bool,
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
    let by_link = form.delivery.as_deref() == Some("link");
    let email = if by_link {
        String::new()
    } else {
        form.email.unwrap_or_default()
    };
    // (ai) Already invited: send an update on that request instead, so they keep one thread with "what changed".
    if let Some(existing) = match by_link {
        true => None,
        false => status::existing(team, agreement, &email).await?,
    } {
        let message = match ops::send_update(team, agreement, existing, &user, form.message.as_deref())
            .await?
            .or_abort(404)?
        {
            Ok(()) => "They already had a review request, so we sent an update on it instead, with a fresh link and what changed since they last looked.".to_string(),
            Err(refusal) => refusal.to_string(),
        };
        return Ok(Redirect::back().with("status", message));
    }
    let advisor = form.advisor.then(|| form.name.trim().to_string());
    let invitation = NewInvitationDto {
        name: form.name,
        email,
        organization: form.organization,
        message: form.message,
        advisor: form.advisor,
        by_link,
    };
    let message = match ops::invite(team, agreement, &user, invitation).await?.or_abort(404)? {
        // (ai) Only a hash of the link is kept, so this is the one time the sender can see it: the page shows it with
        // a copy button.
        Ok(Some(link)) => {
            inertia::flash("review_link", link)?;
            return Ok(Redirect::back());
        }
        Ok(None) => match advisor {
            Some(name) => format!("Asked {name} for advice."),
            None => "Review request sent.".to_string(),
        },
        Err(refusal) => refusal.to_string(),
    };

    Ok(Redirect::back().with("status", message))
}

async fn member_team(user: &User, agreement: Uuid) -> laravel::Result<Uuid> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(user, team).await?.or_abort(404)?;

    Ok(team)
}
