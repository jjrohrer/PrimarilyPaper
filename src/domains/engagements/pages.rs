use laravel::prelude::*;
use laravel::str::Uuid;

use super::{ops, status};
use crate::domains::teams;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Name {
    #[validate(required, max_length(200))]
    name: String,
}

/// (ai) `POST /engagements`: a new, empty engagement in the current team.
pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<Name>) -> laravel::Result<Redirect> {
    let team = teams::status::current_team(&user).await?.or_abort(409)?;
    let engagement = ops::create(team.id, &form.name).await?;

    Ok(Redirect::back().with("status", format!("Created the engagement “{}”.", engagement.name)))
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
