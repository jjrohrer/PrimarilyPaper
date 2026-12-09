//! (ai) Signing from inside the app (`/signatures/{signer}`), for a signer who has an account with the email the
//! request was sent to. Same page and same record as the emailed link, without the trip to the inbox.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;

use super::sign_pages::{Signature, outcome};
use super::{SignerKey, ops, status};
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>, Params(signer): Params<Uuid>) -> laravel::Result<Page> {
    let key = SignerKey::Account(&user, signer);
    ops::mark_viewed(key).await?;
    let signing = status::for_signer(key).await?.or_abort(404)?;

    Ok(inertia::render("domains/signing/Sign", props! { signing }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(signer): Params<Uuid>,
    input: ValidRequest<Signature>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let result = ops::sign(
        SignerKey::Account(&user, signer),
        &form.name,
        &request.ip().to_string(),
        request.header("user-agent"),
        form.older,
    )
    .await?
    .or_abort(404)?;

    Ok(Redirect::back().with("status", outcome(result)))
}
