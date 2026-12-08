//! (ai) The page behind the other side's emailed link (`/review/{token}`). No account needed: the link is the key,
//! and only its SHA-256 is stored.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use super::{ProposalDto, RespondRefusal, ReviewerKey, ops, status};

/// (ai) Their answer. Proposals arrive as a JSON string (a list of `ProposalDto`), like the editor's block tree.
#[laravel::input]
#[validate(anyone)]
pub struct Response {
    #[validate(max_length(200_000))]
    proposals: Option<String>,
    #[validate(max_length(4000))]
    response: Option<String>,
    #[serde(default)]
    ready: bool,
}

pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    let key = ReviewerKey::Token(&token);
    ops::mark_viewed(key).await?;
    let review = status::for_reviewer(key).await?.or_abort(404)?;

    Ok(inertia::render("domains/counterparty/Review", props! { review }))
}

pub async fn store(Params(token): Params<String>, Valid(form): Valid<Response>) -> laravel::Result<Redirect> {
    answer(ReviewerKey::Token(&token), form).await
}

/// (ai) Their answer, by link or from their account.
pub(super) async fn answer(key: ReviewerKey<'_>, form: Response) -> laravel::Result<Redirect> {
    let proposals: Vec<ProposalDto> = match form.proposals.as_deref().filter(|text| !text.trim().is_empty()) {
        Some(text) => match serde_json::from_str(text) {
            Ok(proposals) => proposals,
            Err(_) => invalid!(proposals => "Your proposals couldn't be read. Please try again."),
        },
        None => Vec::new(),
    };
    if proposals.len() > 50 {
        invalid!(proposals => "Please send at most 50 proposals at a time.");
    }

    let outcome = ops::respond(key, proposals, form.response.as_deref(), form.ready)
        .await?
        .or_abort(404)?;

    Ok(match outcome {
        Ok(0) => Redirect::back().with("status", "Thanks. We've told them you're ready to sign."),
        Ok(count) => Redirect::back().with(
            "status",
            format!(
                "Thanks. Your {count} proposed change{} went to them to accept or reject.",
                if count == 1 { "" } else { "s" }
            ),
        ),
        Err(refusal @ RespondRefusal::Empty) => invalid!(proposals => refusal.to_string()),
        Err(refusal) => invalid!(proposals => refusal.to_string()),
    })
}
