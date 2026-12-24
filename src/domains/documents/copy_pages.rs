//! (ai) `POST /agreements/{agreement}/copies`: a new agreement started from this one (the next contract with the same
//! client), then straight into its editor.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::{ops, publication_pages};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Copy {
    #[validate(required, max_length(200))]
    name: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<Copy>,
) -> laravel::Result<Redirect> {
    let team = publication_pages::member_team(&user, agreement).await?;
    let copy = ops::duplicate(team, agreement, &user, form.name.trim())
        .await?
        .or_abort(404)?;

    Ok(Redirect::to(format!("/agreements/{}/edit", copy.id)).with(
        "status",
        "New agreement started from the previous one. Every change is saved as a draft.",
    ))
}
