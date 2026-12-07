//! (ai) A published version's printout (`…/versions/{version}/printout`) and its exact text (`…/versions/{version}/text`).

use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::status;
use crate::domains::signing::SignerKey;
use crate::domains::{documents, teams};
use crate::models::User;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((agreement, version)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let printout = status::printout(team, agreement, version).await?.or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

/// (ai) A signed copy's printout, for the sender's team.
pub async fn signed(
    Authenticated(user): Authenticated<User>,
    Params((agreement, request)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let printout = status::signed_printout(team, agreement, request).await?.or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

/// (ai) A signed copy's printout through a signer's emailed link.
pub async fn for_link(Params(token): Params<String>) -> laravel::Result<Page> {
    let printout = status::signer_printout(SignerKey::Token(&token)).await?.or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

/// (ai) A signed copy's printout from a signer's page in the app.
pub async fn for_signer(
    Authenticated(user): Authenticated<User>,
    Params(signer): Params<Uuid>,
) -> laravel::Result<Page> {
    let printout = status::signer_printout(SignerKey::Account(&user, signer))
        .await?
        .or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

pub async fn text(
    Authenticated(user): Authenticated<User>,
    Params((agreement, version)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Download> {
    let team = member_team(&user, agreement).await?;
    let (name, contents) = status::text(team, agreement, version).await?.or_abort(404)?;

    Ok(Download::new(name, contents))
}

async fn member_team(user: &User, agreement: Uuid) -> laravel::Result<Uuid> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(user, team).await?.or_abort(404)?;

    Ok(team)
}
