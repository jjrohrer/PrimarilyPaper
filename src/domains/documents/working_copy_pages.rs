//! (ai) The editor's safety net (`PUT` / `DELETE /agreements/{agreement}/working-copy`): what the person is typing in
//! one section, kept as they type so a closed tab or a crash doesn't lose it. Quiet by design: no page, no flash.

use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use super::{WorkingEditDto, ops, publication_pages};
use crate::models::User;

/// (ai) The section's words arrive as a JSON string, like the editor's drafts.
#[laravel::input]
#[validate(authenticated)]
pub struct KeptTyping {
    base_version_id: Uuid,
    #[validate(required, max_length(200))]
    block_id: String,
    #[validate(required, max_length(200_000))]
    edit: String,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<KeptTyping>,
) -> laravel::Result<NoContent> {
    let team = publication_pages::member_team(&user, agreement).await?;
    let Ok(edit) = serde_json::from_str::<WorkingEditDto>(&form.edit) else {
        invalid!(edit => "That typing couldn't be read, so it wasn't kept.");
    };
    if !ops::keep_working_copy(team, agreement, &user, form.base_version_id, &form.block_id, edit).await? {
        return Err(laravel::abort(404));
    }

    Ok(NoContent)
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<NoContent> {
    publication_pages::member_team(&user, agreement).await?;
    ops::clear_working_copy(agreement, &user).await?;

    Ok(NoContent)
}
