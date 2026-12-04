//! (ai) Downloading a signed agreement's two files (`…/files/text` and `…/files/record`) once everyone has signed:
//! for the sender's team, through a signer's emailed link, or from a signer's page in the app.

use laravel::http::Download;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{SignedFile, SignerKey, status};
use crate::domains::{documents, teams};
use crate::models::User;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((agreement, request, file)): Params<(Uuid, Uuid, SignedFile)>,
) -> laravel::Result<Download> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let (name, contents) = status::team_file(team, agreement, request, file).await?.or_abort(404)?;

    Ok(Download::new(name, contents))
}

pub async fn show_for_link(Params((token, file)): Params<(String, SignedFile)>) -> laravel::Result<Download> {
    let (name, contents) = status::signer_file(SignerKey::Token(&token), file)
        .await?
        .or_abort(404)?;

    Ok(Download::new(name, contents))
}

pub async fn show_signed_in(
    Authenticated(user): Authenticated<User>,
    Params((signer, file)): Params<(Uuid, SignedFile)>,
) -> laravel::Result<Download> {
    let (name, contents) = status::signer_file(SignerKey::Account(&user, signer), file)
        .await?
        .or_abort(404)?;

    Ok(Download::new(name, contents))
}
