//! (ai) The reviewer's autosave (`PUT /review/{token}/draft`, or `/review-requests/{invitation}/draft` from their
//! account): their unsent proposals, kept on the server as they work. It answers with the page itself, so the save
//! costs one request and the page learns when the draft was saved.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use super::{ReviewDraftDto, ReviewerKey, ops, status};
use crate::models::User;

/// (ai) The draft arrives as a JSON string, like the answer's proposals.
#[laravel::input]
#[validate(anyone)]
pub struct DraftForm {
    #[validate(required, max_length(200_000))]
    draft: String,
}

/// (ai) Not a page of its own: a stray visit (a reload of an old address) goes to the review.
pub async fn show(Params(token): Params<String>) -> Redirect {
    Redirect::to(format!("/review/{token}"))
}

pub async fn show_signed_in(Params(invitation): Params<Uuid>) -> Redirect {
    Redirect::to(format!("/review-requests/{invitation}"))
}

pub async fn update(Params(token): Params<String>, Valid(form): Valid<DraftForm>) -> laravel::Result<Page> {
    save(ReviewerKey::Token(&token), form).await
}

pub async fn update_signed_in(
    Authenticated(user): Authenticated<User>,
    Params(invitation): Params<Uuid>,
    Valid(form): Valid<DraftForm>,
) -> laravel::Result<Page> {
    save(ReviewerKey::Account(&user, invitation), form).await
}

async fn save(key: ReviewerKey<'_>, form: DraftForm) -> laravel::Result<Page> {
    let Ok(draft) = serde_json::from_str::<ReviewDraftDto>(&form.draft) else {
        invalid!(draft => "Your draft couldn't be read, so it wasn't saved.");
    };
    if draft.proposals.len() > 50 {
        invalid!(draft => "Please keep to at most 50 proposals at a time.");
    }
    if !ops::save_draft(key, draft).await? {
        return Err(laravel::abort(404));
    }
    let review = status::for_reviewer(key).await?.or_abort(404)?;

    Ok(inertia::render("domains/counterparty/Review", props! { review }))
}
