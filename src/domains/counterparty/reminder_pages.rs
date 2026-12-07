//! (ai) Reminding the other side (`POST /agreements/{a}/review-invitations/{invitation}/reminders`): their link
//! again, by email, at most once a day.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::ops;
use crate::domains::{documents, teams};
use crate::models::User;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((agreement, invitation)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Redirect> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let message = match ops::remind(team, agreement, invitation).await?.or_abort(404)? {
        Ok(name) => format!("Reminded {name}. Their new link replaces the one in earlier emails."),
        Err(refusal) => refusal.to_string(),
    };

    Ok(Redirect::back().with("status", message))
}
