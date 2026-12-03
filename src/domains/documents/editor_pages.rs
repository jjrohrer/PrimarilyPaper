use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{publication_pages, status};
use crate::models::User;

/// (ai) `?section=<block id>` asks for that section's history; the editor requests it with a partial reload.
#[laravel::query]
pub struct EditorQuery {
    section: Option<String>,
}

/// (ai) The agreement in the block editor. Every change the person makes is saved as a draft (see `draft_pages`).
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Query(query): Query<EditorQuery>,
) -> laravel::Result<Page> {
    let team = publication_pages::member_team(&user, agreement).await?;
    let editor = status::editor(team, agreement).await?.or_abort(404)?;
    let section = query.section;

    Ok(inertia::render(
        "domains/documents/Edit",
        props! {
            editor,
            history => inertia::optional(async move || match section {
                Some(section) => status::section_history(team, agreement, &section).await,
                None => Ok(None),
            }),
        },
    ))
}
