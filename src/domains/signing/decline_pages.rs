//! (ai) Declining to sign (`POST /sign/{token}/decline`), with an optional reason for the sender.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::{SignerKey, ops};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Decline {
    #[validate(max_length(2000))]
    pub(super) reason: Option<String>,
}

pub async fn store(Params(token): Params<String>, Valid(form): Valid<Decline>) -> laravel::Result<Redirect> {
    decline(SignerKey::Token(&token), form).await
}

/// (ai) `POST /signatures/{signer}/decline`: the same, from inside the app.
pub async fn store_signed_in(
    Authenticated(user): Authenticated<User>,
    Params(signer): Params<Uuid>,
    Valid(form): Valid<Decline>,
) -> laravel::Result<Redirect> {
    decline(SignerKey::Account(&user, signer), form).await
}

async fn decline(key: SignerKey<'_>, form: Decline) -> laravel::Result<Redirect> {
    let message = match ops::decline(key, form.reason.as_deref()).await?.or_abort(404)? {
        Ok(()) => "You declined to sign. The sender has been told.".to_string(),
        Err(refusal) => refusal.to_string(),
    };

    Ok(Redirect::back().with("status", message))
}
