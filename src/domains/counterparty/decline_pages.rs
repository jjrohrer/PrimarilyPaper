//! (ai) The other side walks away (`POST /review/{token}/declines`, or `/review-requests/{invitation}/declines` from
//! their account): "We won't proceed", with an optional reason. The sender hears at once and the review is closed.

use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use super::{ReviewerKey, ops};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Decline {
    #[validate(max_length(4000))]
    reason: Option<String>,
}

pub async fn store(Params(token): Params<String>, Valid(form): Valid<Decline>) -> laravel::Result<Redirect> {
    declined(ReviewerKey::Token(&token), form).await
}

pub async fn store_signed_in(
    Authenticated(user): Authenticated<User>,
    Params(invitation): Params<Uuid>,
    Valid(form): Valid<Decline>,
) -> laravel::Result<Redirect> {
    declined(ReviewerKey::Account(&user, invitation), form).await
}

async fn declined(key: ReviewerKey<'_>, form: Decline) -> laravel::Result<Redirect> {
    match ops::decline(key, form.reason.as_deref()).await?.or_abort(404)? {
        Ok(sender) => Ok(Redirect::back().with("status", format!("Sent: {sender} knows you won't proceed."))),
        Err(refusal) => invalid!(reason => refusal.to_string()),
    }
}
