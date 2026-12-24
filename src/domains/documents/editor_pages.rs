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
    // (ai) Editing a signed agreement makes a new version that needs signing again; the editor says so.
    let signed_version = crate::domains::signing::status::signed_version(agreement).await?;
    // (ai) Typing they hadn't committed when the page last closed, to recover.
    let working_copy = status::working_copy(team, agreement, &user).await?;
    // (ai) An imported agreement names the file it came from until someone has checked the conversion.
    let original = crate::domains::imports::status::original_of(agreement).await?;
    // (ai) A copy of a previous agreement says which, and how many sections differ from it so far.
    let source = status::source_comparison(team, agreement).await?;

    Ok(inertia::render(
        "domains/documents/Edit",
        props! {
            editor,
            signed_version,
            working_copy,
            original,
            source,
            history => inertia::optional(async move || match section {
                Some(section) => status::section_history(team, agreement, &section).await,
                None => Ok(None),
            }),
        },
    ))
}
