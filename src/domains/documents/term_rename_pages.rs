use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use super::{TermRenameRefusal, ops, publication_pages};
use crate::models::User;

/// (ai) Renaming a defined term everywhere it is used, from the editor's Defined terms card.
#[laravel::input]
#[validate(authenticated)]
pub struct NewTermRename {
    base_version_id: Uuid,
    #[validate(required, max_length(80))]
    from: String,
    #[validate(required, max_length(80))]
    to: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<NewTermRename>,
) -> laravel::Result<Redirect> {
    let team = publication_pages::member_team(&user, agreement).await?;
    let to = form.to.split_whitespace().collect::<Vec<_>>().join(" ");
    if !to.starts_with(char::is_uppercase) || to.contains(['"', '\u{201c}', '\u{201d}']) {
        invalid!(to => "Start the new name with a capital letter, without quotation marks.");
    }
    if to == form.from {
        invalid!(to => "That's the name it already has.");
    }

    let outcome = ops::rename_term(team, agreement, &user, form.base_version_id, &form.from, &to)
        .await?
        .or_abort(404)?;

    Ok(match outcome {
        Ok((saved, places)) => Redirect::back().with(
            "status",
            format!(
                "Renamed \"{}\" to \"{to}\" in {places} place{}. Saved as draft {}.",
                form.from,
                if places == 1 { "" } else { "s" },
                saved.version
            ),
        ),
        Err(TermRenameRefusal::Taken(name)) => {
            invalid!(to => format!("\"{name}\" is already defined here. Pick a name that isn't in use."))
        }
        Err(refusal) => Redirect::back().with("status", refusal.to_string()),
    })
}
