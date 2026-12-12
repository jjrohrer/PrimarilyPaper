//! (ai) The page behind the other side's emailed link (`/review/{token}`). No account needed: the link is the key,
//! and only its SHA-256 is stored.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use super::{ProposalDto, RespondRefusal, ReviewerKey, SignatoryDto, ops, status};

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
    #[validate(max_length(200))]
    signatory_name: Option<String>,
    #[validate(max_length(200))]
    signatory_email: Option<String>,
    #[validate(max_length(200))]
    signatory_title: Option<String>,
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

    let field = |value: &Option<String>| {
        value
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
    };
    let signatory = match (field(&form.signatory_name), field(&form.signatory_email)) {
        (Some(name), Some(email)) if email.contains('@') => Some(SignatoryDto {
            name,
            email: email.to_lowercase(),
            title: field(&form.signatory_title),
        }),
        (None, None) => None,
        _ => invalid!(signatory_email => "Enter the signer's name and a full email address, or leave both blank."),
    };

    let stale = status::stale(key).await?;
    let advisor = status::find(key).await?.is_some_and(|invitation| invitation.advisor);
    let outcome = ops::respond(key, proposals, form.response.as_deref(), form.ready, signatory)
        .await?
        .or_abort(404)?;

    Ok(match outcome {
        Ok(0) if advisor => Redirect::back().with("status", "Sent: your note."),
        Ok(0) => Redirect::back().with(
            "status",
            match stale {
                Some((version, newest)) => format!("Sent: ready to sign version {version} ({newest} is current)."),
                None => "Sent: ready to sign.".to_string(),
            },
        ),
        Ok(count) => Redirect::back().with(
            "status",
            format!("Sent: {count} proposed change{}.", if count == 1 { "" } else { "s" }),
        ),
        Err(refusal @ RespondRefusal::Empty) => invalid!(proposals => refusal.to_string()),
        Err(refusal) => invalid!(proposals => refusal.to_string()),
    })
}
