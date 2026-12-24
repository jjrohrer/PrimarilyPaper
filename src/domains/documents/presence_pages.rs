//! (ai) Who else is editing (`PUT` / `DELETE /agreements/{agreement}/presence/{tab}`): each open editor tab says it's
//! there and which section it has open, and hears who else is and what they've saved since. The editor asks only while
//! someone is using the tab, so this never keeps an idle session signed in.

use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{PresenceDto, ops, publication_pages, status};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Here {
    /// (ai) The version this tab's text comes from, to hear what was saved since.
    base_version_id: Uuid,
    #[validate(max_length(200))]
    block_id: Option<String>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((agreement, tab)): Params<(Uuid, Uuid)>,
    Valid(form): Valid<Here>,
) -> laravel::Result<Json<PresenceDto>> {
    let team = publication_pages::member_team(&user, agreement).await?;
    if !ops::keep_presence(team, agreement, &user, tab, form.block_id).await? {
        return Err(laravel::abort(404));
    }

    Ok(Json(PresenceDto {
        people: status::others_editing(agreement, &user, tab).await?,
        elsewhere: status::changed_since(agreement, &user, form.base_version_id).await?,
    }))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((agreement, tab)): Params<(Uuid, Uuid)>,
) -> laravel::Result<NoContent> {
    publication_pages::member_team(&user, agreement).await?;
    ops::clear_presence(agreement, &user, tab).await?;

    Ok(NoContent)
}
