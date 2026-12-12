//! (ai) Withdrawing a request for review (`POST /agreements/{a}/review-invitations/{invitation}/withdrawals`): their
//! link stops showing the agreement, and they're told by email.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::ops;
use crate::domains::{documents, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewWithdrawal {
    #[validate(max_length(2000))]
    note: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((agreement, invitation)): Params<(Uuid, Uuid)>,
    Valid(form): Valid<NewWithdrawal>,
) -> laravel::Result<Redirect> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let outcome = ops::withdraw(team, agreement, invitation, &user, form.note.as_deref())
        .await?
        .or_abort(404)?;

    Ok(Redirect::back().with(
        "status",
        match outcome {
            Ok((name, true, _)) => format!("Removed. {name} can no longer open this agreement, and they've been told."),
            Ok((name, false, true)) => format!("Withdrawn. {name}'s link no longer opens the agreement."),
            Ok((name, false, false)) => {
                format!("Withdrawn. {name}'s link no longer opens the agreement, and they've been told.")
            }
            Err(refusal) => refusal.to_string(),
        },
    ))
}
