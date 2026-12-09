//! (ai) Correcting a signer's email address (`POST /agreements/{a}/signatures/{request}/signers/{signer}/emails`): the
//! fresh link goes to the new address. The sender never sees a link, so nobody can sign in someone else's name.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::ops;
use crate::domains::{documents, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewEmail {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((agreement, request, signer)): Params<(Uuid, Uuid, Uuid)>,
    Valid(form): Valid<NewEmail>,
) -> laravel::Result<Redirect> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let message = match ops::change_email(team, agreement, request, signer, &form.email, &user)
        .await?
        .or_abort(404)?
    {
        Ok(name) => format!(
            "Sent {name} a fresh link at {}. The link at the old address no longer works.",
            form.email
        ),
        Err(refusal) => refusal.to_string(),
    };

    Ok(Redirect::back().with("status", message))
}
