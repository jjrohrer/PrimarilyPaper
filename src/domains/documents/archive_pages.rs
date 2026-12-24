//! (ai) Archiving an agreement (`POST`) hides it from the team's list and from MCP; restoring it (`DELETE`) brings it
//! back. Nothing is deleted, so its versions and history stay.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::publication_pages::member_team;
use super::{ops, status};
use crate::domains::signing;
use crate::models::User;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    // (ai) A shelved agreement mustn't stay signable: any open signing is withdrawn, and the signers are told.
    let withdrawn = signing::ops::cancel_open(team, agreement).await?;
    if !ops::set_archived(team, agreement, true).await? {
        return Err(laravel::abort(404));
    }

    let message = if withdrawn > 0 {
        "Archived, and its open signing request withdrawn (the signers were told). Restore it any time from Archived below."
    } else {
        "Archived. Restore it any time from Archived below."
    };
    let list = match status::placement(agreement).await? {
        Some((_, Some(engagement))) => format!("/engagements/{engagement}"),
        _ => "/agreements".to_string(),
    };
    Ok(Redirect::to(list).with("status", message))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    if !ops::set_archived(team, agreement, false).await? {
        return Err(laravel::abort(404));
    }

    Ok(Redirect::back().with("status", "Restored."))
}
