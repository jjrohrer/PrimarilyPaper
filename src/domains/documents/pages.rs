use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::status;
use crate::domains::teams;
use crate::models::User;

/// (ai) Home after signing in: the current team's agreements.
#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let team = teams::status::current_team(&user).await?;
    let agreements = match &team {
        Some(team) => status::list_for_team(team.id).await?,
        None => Vec::new(),
    };

    Ok(inertia::render("domains/documents/Index", props! { agreements }))
}
