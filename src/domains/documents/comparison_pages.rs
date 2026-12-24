//! (ai) `GET /agreements/{agreement}/comparison`: an agreement against the one it was copied from (the previous
//! agreement with the same client), section by section, newest draft included.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{publication_pages, status};
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>, Params(agreement): Params<Uuid>) -> laravel::Result<Page> {
    let team = publication_pages::member_team(&user, agreement).await?;
    let comparison = status::source_comparison(team, agreement).await?.or_abort(404)?;
    let title = status::current_in_team(team, agreement).await?.or_abort(404)?.title;

    Ok(inertia::render(
        "domains/documents/Comparison",
        props! { "id" => agreement, title, comparison },
    ))
}
