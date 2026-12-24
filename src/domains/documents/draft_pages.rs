use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::blocks::Block;
use super::{CombinedDto, ops, publication_pages, status};
use crate::models::User;

/// (ai) The editor's save: the whole block tree as the person now sees it, the version it started from, and a
/// one-line summary ("Edited Section 4", "Moved Section 3 up") that the section histories show. The tree arrives as a
/// JSON string because it is recursive; it is parsed into the same `Block` type the compiler checks.
#[laravel::input]
#[validate(authenticated)]
pub struct NewDraft {
    base_version_id: Uuid,
    #[validate(required, max_length(2_000_000))]
    blocks: String,
    /// (ai) The tree this edit started from, when it isn't `base_version_id`'s own (see `ops::save_edit_from`).
    #[validate(max_length(2_000_000))]
    ancestor: Option<String>,
    #[validate(max_length(200))]
    summary: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<NewDraft>,
) -> laravel::Result<Redirect> {
    let team = publication_pages::member_team(&user, agreement).await?;
    let Ok(blocks) = serde_json::from_str::<Vec<Block>>(&form.blocks) else {
        return Ok(Redirect::back().with("status", "That change could not be read, so it was not saved."));
    };
    let ancestor = form
        .ancestor
        .as_deref()
        .and_then(|tree| serde_json::from_str::<Vec<Block>>(tree).ok());
    // (ai) What others saved since this tab's version, to say what was combined in.
    let elsewhere = status::changed_since(agreement, &user, form.base_version_id).await?;
    let outcome = ops::save_edit_from(
        team,
        agreement,
        &user,
        form.base_version_id,
        ancestor,
        blocks,
        &form.summary,
    )
    .await?
    .or_abort(404)?;

    Ok(match outcome {
        Ok((saved, combined)) => {
            // (ai) Committed: the typing kept as a safety net is in the draft now.
            ops::clear_working_copy(agreement, &user).await?;
            if combined {
                inertia::flash("combined", CombinedDto { elsewhere })?;
            }
            Redirect::back().with("status", format!("Saved as draft {}.", saved.version))
        }
        Err(refusal) => Redirect::back().with("status", refusal.to_string()),
    })
}
