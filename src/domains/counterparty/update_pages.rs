//! (ai) "Send them an update" on the counterparty review page: email the other side what was decided.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::ops;
use crate::domains::{documents, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewUpdate {
    #[validate(max_length(2000))]
    note: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((agreement, invitation)): Params<(Uuid, Uuid)>,
    Valid(form): Valid<NewUpdate>,
) -> laravel::Result<Redirect> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let outcome = ops::send_update(team, agreement, invitation, &user, form.note.as_deref())
        .await?
        .or_abort(404)?;

    Ok(Redirect::back().with(
        "status",
        match outcome {
            Ok(()) => "Sent. They have an email with what you decided and a fresh link.".to_string(),
            Err(refusal) => refusal.to_string(),
        },
    ))
}
