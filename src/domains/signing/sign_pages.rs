//! (ai) The page behind a signer's emailed link (`/sign/{token}`). No account needed: the link is the key, and only
//! its SHA-256 is stored. Signing takes a typed name and consent to sign electronically.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::{SignRefusal, SignerKey, ops, status};

#[laravel::input]
#[validate(anyone)]
pub struct Signature {
    #[validate(required, max_length(200))]
    pub(super) name: String,
    /// (ai) Consent to sign electronically: the rule is the point, the value is always true once it passes.
    #[validate(accepted)]
    #[allow(dead_code)]
    consent: bool,
    /// (ai) Signing a version that a newer published one has replaced, knowingly.
    #[serde(default)]
    pub(super) older: bool,
}

pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    ops::mark_viewed(SignerKey::Token(&token)).await?;
    let signing = status::for_signer(SignerKey::Token(&token)).await?.or_abort(404)?;

    Ok(inertia::render("domains/signing/Sign", props! { signing }))
}

pub async fn store(Params(token): Params<String>, input: ValidRequest<Signature>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let result = ops::sign(
        SignerKey::Token(&token),
        &form.name,
        &request.ip().to_string(),
        request.header("user-agent"),
        form.older,
    )
    .await?
    .or_abort(404)?;

    Ok(Redirect::back().with("status", outcome(result)))
}

pub(super) fn outcome(result: Result<bool, SignRefusal>) -> String {
    match result {
        Ok(true) => "Signed. All parties have signed; the signed copy has been emailed to you.".to_string(),
        Ok(false) => "Signed. You will receive the signed copy by email once all parties have signed.".to_string(),
        Err(refusal) => refusal.to_string(),
    }
}
