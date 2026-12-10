//! (ai) Archiving a note (`POST`) takes it out of the inbox; restoring it (`DELETE`) puts it back. Nothing is deleted.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::ops;
use crate::models::User;

pub async fn store(Authenticated(user): Authenticated<User>, Params(item): Params<Uuid>) -> laravel::Result<Redirect> {
    if !ops::set_archived(&user, item, true).await? {
        return Err(laravel::abort(404));
    }

    Ok(Redirect::back().with("status", "Archived."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Uuid>,
) -> laravel::Result<Redirect> {
    if !ops::set_archived(&user, item, false).await? {
        return Err(laravel::abort(404));
    }

    Ok(Redirect::back().with("status", "Moved to inbox."))
}
