use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{Decision, SuggestionRefusal, ops, status};
use crate::domains::{documents, hashing, signing, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct DecisionForm {
    pub(super) decision: Decision,
}

/// (ai) Every suggestion cluster on an agreement, newest first, with what each change would do.
pub async fn index(Authenticated(user): Authenticated<User>, Params(agreement): Params<Uuid>) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let (agreement, clusters) = status::for_document(team, agreement).await?.or_abort(404)?;
    let fingerprint = hashing::fingerprint(&agreement.content_hash);
    // (ai) Accepting saves a new version; on a signed agreement that means everyone signs again, so the page says so.
    let signed_version = signing::status::signed_version(agreement.id).await?;

    Ok(inertia::render(
        "domains/suggestions/Index",
        props! { agreement, clusters, fingerprint, signed_version },
    ))
}

/// (ai) Accept or reject one suggestion.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((agreement, suggestion)): Params<(Uuid, Uuid)>,
    Valid(form): Valid<DecisionForm>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;

    decide(&user, team, agreement, &[suggestion], form.decision).await
}

pub(super) async fn decide(
    user: &User,
    team: Uuid,
    agreement: Uuid,
    ids: &[Uuid],
    decision: Decision,
) -> laravel::Result<Redirect> {
    let message = match decision {
        Decision::Accept => match ops::accept(team, agreement, user, ids).await? {
            Ok(_) => format!(
                "Accepted {}: saved as a draft. Publish it from Versions when you're ready, so the other side can see it.",
                plural(ids.len())
            ),
            Err(SuggestionRefusal::NotFound) => return Err(laravel::abort(404)),
            Err(refusal) => refusal.to_string(),
        },
        Decision::Reject => match ops::reject(team, agreement, ids).await? {
            Ok(count) => format!("Rejected {}.", plural(count)),
            Err(SuggestionRefusal::NotFound) => return Err(laravel::abort(404)),
            Err(refusal) => refusal.to_string(),
        },
    };

    Ok(Redirect::back().with("status", message))
}

pub(super) async fn member_team(user: &User, agreement: Uuid) -> laravel::Result<Uuid> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(user, team).await?.or_abort(404)?;

    Ok(team)
}

fn plural(count: usize) -> String {
    if count == 1 {
        "1 suggestion".to_string()
    } else {
        format!("{count} suggestions")
    }
}
