//! (ai) The reviewer moves their review to the newest published version (`POST /review/{token}/newest`, or
//! `/review-requests/{invitation}/newest` from their account), so they never approve an out-of-date one.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::{ReviewerKey, ops};
use crate::models::User;

pub async fn store(Params(token): Params<String>) -> laravel::Result<Redirect> {
    moved(ops::move_to_newest(ReviewerKey::Token(&token)).await?)
}

pub async fn store_signed_in(
    Authenticated(user): Authenticated<User>,
    Params(invitation): Params<Uuid>,
) -> laravel::Result<Redirect> {
    moved(ops::move_to_newest(ReviewerKey::Account(&user, invitation)).await?)
}

fn moved(version: Option<String>) -> laravel::Result<Redirect> {
    Ok(match version {
        Some(version) => Redirect::back().with("status", format!("Now reviewing version {version}.")),
        None => Redirect::back(),
    })
}
