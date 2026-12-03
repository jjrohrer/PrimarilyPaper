//! (ai) A note's read mark: `DELETE` marks it unread again, to come back to later. (Opening a note marks it read.)

use laravel::prelude::*;
use laravel::str::Uuid;

use super::ops;
use crate::models::User;

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Uuid>,
) -> laravel::Result<Redirect> {
    if !ops::mark_unread(&user, item).await? {
        return Err(laravel::abort(404));
    }

    Ok(Redirect::back())
}
