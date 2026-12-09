//! (ai) Declining to sign (`POST /sign/{token}/decline`), with an optional reason for the sender, or asking to
//! review it first (`POST /sign/{token}/review`).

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

/// (ai) `POST /sign/{token}/review`: review it first, through a review link of their own.
pub async fn review(Params(token): Params<String>) -> laravel::Result<Redirect> {
    ask_to_review(SignerKey::Token(&token)).await
}

/// (ai) `POST /signatures/{signer}/review`: the same, from inside the app.
pub async fn review_signed_in(
    Authenticated(user): Authenticated<User>,
    Params(signer): Params<Uuid>,
) -> laravel::Result<Redirect> {
    ask_to_review(SignerKey::Account(&user, signer)).await
}

async fn ask_to_review(key: SignerKey<'_>) -> laravel::Result<Redirect> {
    Ok(match ops::ask_to_review(key).await?.or_abort(404)? {
        Ok((id, token)) => {
            let to = match key {
                SignerKey::Token(_) => format!("/review/{token}"),
                SignerKey::Account(..) => format!("/review-requests/{id}"),
            };
            Redirect::to(to).with(
                "status",
                "Review opened. The sender has been told; you can still sign later.",
            )
        }
        Err(why) => Redirect::back().with("status", why),
    })
}
