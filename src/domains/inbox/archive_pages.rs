//! (ai) Archiving a note (`POST`) takes it out of the inbox; restoring it (`DELETE`) puts it back. Nothing is deleted.

use laravel::prelude::*;
use laravel::str::Uuid;

use super::ops;
use crate::models::User;

pub async fn store(Authenticated(user): Authenticated<User>, Params(item): Params<Uuid>) -> laravel::Result<Redirect> {
    let Some(title) = ops::set_archived(&user, item, true).await? else {
        return Err(laravel::abort(404));
    };

    // (ai) Named, so two in a row are different words: VoiceOver won't repeat an identical message (A11Y-29).
    Ok(Redirect::back().with("status", format!("Archived: {}.", title.trim_end_matches('.'))))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let Some(title) = ops::set_archived(&user, item, false).await? else {
        return Err(laravel::abort(404));
    };

    // (ai) Named, so two in a row are different words: VoiceOver won't repeat an identical message (A11Y-29).
    Ok(Redirect::back().with("status", format!("Moved to inbox: {}.", title.trim_end_matches('.'))))
}
