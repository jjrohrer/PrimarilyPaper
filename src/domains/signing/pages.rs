//! (ai) An agreement's signing page (`/agreements/{id}/signatures`): send the newest published version for signature,
//! follow who has signed, and withdraw an open request.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{NewSignerDto, ops, status};
use crate::domains::{documents, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewRequest {
    #[validate(required, min_items(1), max_items(6))]
    signers: Vec<NewSigner>,
}

#[laravel::input]
pub struct NewSigner {
    #[validate(required, max_length(100))]
    party: String,
    #[validate(max_length(200))]
    organization: Option<String>,
    #[validate(required, max_length(200))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(max_length(100))]
    title: Option<String>,
    #[validate(max_length(500))]
    notice_address: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>, Params(agreement): Params<Uuid>) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let signing = status::page(&user, team, agreement).await?.or_abort(404)?;
    let me = props_me(&user);

    Ok(inertia::render("domains/signing/Index", props! { signing, me }))
}

/// (ai) One request as a signed copy: the exact text, the signature block and, once complete, the two files.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((agreement, request)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let copy = status::copy(team, agreement, request).await?.or_abort(404)?;

    Ok(inertia::render("domains/signing/Show", props! { copy }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<NewRequest>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    let signers = form
        .signers
        .into_iter()
        .map(|signer| NewSignerDto {
            party: signer.party,
            organization: signer.organization,
            name: signer.name,
            email: signer.email,
            title: signer.title,
            notice_address: signer.notice_address,
        })
        .collect();
    let message = match ops::send(team, agreement, &user, signers).await?.or_abort(404)? {
        Ok(_) => "Sent for signature. Each signer has an email with their link.".to_string(),
        Err(refusal) => refusal.to_string(),
    };

    Ok(Redirect::back().with("status", message))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((agreement, request)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    if !ops::cancel(team, agreement, request).await? {
        return Err(laravel::abort(404));
    }

    Ok(Redirect::back().with("status", "Withdrawn. The signing links no longer work."))
}

#[derive(serde::Serialize)]
struct Me {
    name: String,
    email: String,
}

fn props_me(user: &User) -> Me {
    Me {
        name: user.name.clone(),
        email: user.email.clone(),
    }
}

async fn member_team(user: &User, agreement: Uuid) -> laravel::Result<Uuid> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(user, team).await?.or_abort(404)?;

    Ok(team)
}
