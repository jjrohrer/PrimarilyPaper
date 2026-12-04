//! (ai) Declining to sign (`POST /sign/{token}/decline`), with an optional reason for the sender.

use laravel::prelude::*;

use super::ops;

#[laravel::input]
#[validate(anyone)]
pub struct Decline {
    #[validate(max_length(2000))]
    reason: Option<String>,
}

pub async fn store(Params(token): Params<String>, Valid(form): Valid<Decline>) -> laravel::Result<Redirect> {
    let message = match ops::decline(&token, form.reason.as_deref()).await?.or_abort(404)? {
        Ok(()) => "You declined to sign. The sender has been told.".to_string(),
        Err(refusal) => refusal.to_string(),
    };

    Ok(Redirect::back().with("status", message))
}
