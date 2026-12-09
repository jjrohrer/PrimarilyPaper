//! (ai) A fresh signing link for one signer (`POST /agreements/{a}/signatures/{request}/signers/{signer}/links`), shown
//! once to the sender to copy and pass on; the old link stops working. Nothing is emailed.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::ops;
use crate::domains::{documents, teams};
use crate::models::User;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((agreement, request, signer)): Params<(Uuid, Uuid, Uuid)>,
) -> laravel::Result<Redirect> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;

    Ok(
        match ops::fresh_link(team, agreement, request, signer).await?.or_abort(404)? {
            Ok((name, link)) => Redirect::back().with("fresh_link", format!("{name}\n{link}")),
            Err(refusal) => Redirect::back().with("status", refusal.to_string()),
        },
    )
}
