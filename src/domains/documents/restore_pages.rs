use laravel::prelude::*;
use laravel::str::Uuid;

use super::{ops, publication_pages};
use crate::models::User;

/// (ai) Roll the whole agreement back to an earlier version; the editor's undo and redo use this too.
#[laravel::input]
#[validate(authenticated)]
pub struct NewRestore {
    base_version_id: Uuid,
    from_version_id: Uuid,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<NewRestore>,
) -> laravel::Result<Redirect> {
    let team = publication_pages::member_team(&user, agreement).await?;
    let outcome = ops::restore(team, agreement, &user, form.base_version_id, form.from_version_id)
        .await?
        .or_abort(404)?;

    Ok(match outcome {
        Ok(_) => Redirect::back().with(
            "status",
            "Restored that version's text as a draft. Nothing changes for anyone until you publish it.",
        ),
        Err(refusal) => Redirect::back().with("status", refusal.to_string()),
    })
}
