//! (ai) Reviewing from inside the app (`/review-requests/{invitation}`), for someone invited who has an account with
//! that email. Same page and same answer as the emailed link, reached from their inbox.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::review_pages::{Response, answer};
use super::{ReviewerKey, ops, status};
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>, Params(invitation): Params<Uuid>) -> laravel::Result<Page> {
    let key = ReviewerKey::Account(&user, invitation);
    ops::mark_viewed(key).await?;
    let review = status::for_reviewer(key).await?.or_abort(404)?;

    Ok(inertia::render("domains/counterparty/Review", props! { review }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(invitation): Params<Uuid>,
    Valid(form): Valid<Response>,
) -> laravel::Result<Redirect> {
    answer(ReviewerKey::Account(&user, invitation), form).await
}
