//! (ai) The page behind a signer's emailed link (`/sign/{token}`). No account needed: the link is the key, and only
//! its SHA-256 is stored. Signing takes a typed name and consent to sign electronically.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::{ops, status};

#[laravel::input]
#[validate(anyone)]
pub struct Signature {
    #[validate(required, max_length(200))]
    name: String,
    #[validate(accepted)]
    consent: bool,
}

pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    let signing = status::for_signer(&token).await?.or_abort(404)?;
    ops::mark_viewed(&token).await?;

    Ok(inertia::render("domains/signing/Sign", props! { signing, token }))
}

pub async fn store(Params(token): Params<String>, input: ValidRequest<Signature>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let _ = form.consent;
    let message = match ops::sign(
        &token,
        &form.name,
        &request.ip().to_string(),
        request.header("user-agent"),
    )
    .await?
    .or_abort(404)?
    {
        Ok(()) => "Signed. Thank you! Once everyone has signed, you'll get the signed copy by email.".to_string(),
        Err(refusal) => refusal.to_string(),
    };

    Ok(Redirect::back().with("status", message))
}
