use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::status;
use crate::domains::{documents, hashing, teams};
use crate::models::User;

/// (ai) Every review of an agreement's current version, lined up clause by clause.
pub async fn index(Authenticated(user): Authenticated<User>, Params(agreement): Params<Uuid>) -> laravel::Result<Page> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let agreement = documents::status::current_in_team(team, agreement)
        .await?
        .or_abort(404)?;
    let reviews = status::for_version(agreement.version_id).await?;
    let fingerprint = hashing::fingerprint_of(&agreement.content_hash, &agreement.canonical_text);

    Ok(inertia::render(
        "domains/reviews/Compare",
        props! { agreement, reviews, fingerprint },
    ))
}
