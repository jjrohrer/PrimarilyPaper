//! (ai) Archiving an agreement (`POST`) hides it from the team's list and from MCP; restoring it (`DELETE`) brings it
//! back. Nothing is deleted, so its versions and history stay.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::ops;
use super::publication_pages::member_team;
use crate::models::User;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    if !ops::set_archived(team, agreement, true).await? {
        return Err(laravel::abort(404));
    }

    Ok(Redirect::to("/agreements").with("status", "Archived. Restore it any time from Archived below."))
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
