//! (ai) `PUT /agreements/{agreement}/engagement`: files an agreement under an engagement, a new one, or none.

use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use super::{Choice, ops};
use crate::domains::{documents, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Placement {
    engagement: Option<String>,
    #[validate(max_length(200))]
    new_engagement: Option<String>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<Placement>,
) -> laravel::Result<Redirect> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let Some(choice) = Choice::from_form(
        form.engagement.as_deref().unwrap_or_default(),
        form.new_engagement.as_deref().unwrap_or_default(),
    ) else {
        invalid!(new_engagement => "Name the new engagement.");
    };
    let Ok(engagement) = ops::resolve(team, choice).await? else {
        invalid!(engagement => "Choose one of your engagements.");
    };
    documents::ops::set_engagement(team, agreement, engagement)
        .await?
        .then_some(())
        .or_abort(404)?;

    Ok(Redirect::back().with(
        "status",
        if engagement.is_some() {
            "Moved to the engagement."
        } else {
            "Removed from the engagement."
        },
    ))
}
