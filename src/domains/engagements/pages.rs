use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{ops, status};
use crate::domains::{documents, imports, signing, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Name {
    #[validate(required, max_length(200))]
    name: String,
}

/// (ai) `GET /engagements/{engagement}`: its agreements, and where new ones are started or imported into it.
pub async fn show(Authenticated(user): Authenticated<User>, Params(engagement): Params<Uuid>) -> laravel::Result<Page> {
    let team = teams::status::current_team(&user).await?.or_abort(409)?;
    let engagement = status::in_team(team.id, engagement).await?.or_abort(404)?;
    let mut agreements = documents::status::list_for_team(team.id).await?;
    agreements.retain(|agreement| agreement.engagement_id == Some(engagement.id));
    let mut archived = documents::status::archived_for_team(team.id).await?;
    archived.retain(|agreement| agreement.engagement_id == Some(engagement.id));
    let signatures = signing::status::states_for(team.id).await?;
    let engagements = status::list_for_team(team.id).await?;
    let imported = imports::status::checked_for_team(team.id).await?;

    Ok(inertia::render(
        "domains/engagements/Show",
        props! { engagement, agreements, archived, signatures, engagements, imported },
    ))
}

/// (ai) `POST /engagements`: a new, empty engagement in the current team, opened.
pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<Name>) -> laravel::Result<Redirect> {
    let team = teams::status::current_team(&user).await?.or_abort(409)?;
    let engagement = ops::create(team.id, &form.name).await?;

    Ok(Redirect::to(format!("/engagements/{}", engagement.id))
        .with("status", format!("Created the engagement “{}”.", engagement.name)))
}

/// (ai) `PUT /engagements/{engagement}`: renames it.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(engagement): Params<Uuid>,
    Valid(form): Valid<Name>,
) -> laravel::Result<Redirect> {
    let team = teams::status::current_team(&user).await?.or_abort(409)?;
    status::in_team(team.id, engagement).await?.or_abort(404)?;
    let renamed = ops::rename(team.id, engagement, &form.name).await?.or_abort(404)?;

    Ok(Redirect::back().with("status", format!("Renamed to “{}”.", renamed.name)))
}
