use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{ops, status};
use crate::domains::teams;
use crate::domains::versioning::PublishBump;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewPublication {
    bump: PublishBump,
}

/// (ai) An agreement's versions: what publishing would do now, and every published version with its net changes.
pub async fn index(Authenticated(user): Authenticated<User>, Params(agreement): Params<Uuid>) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let publications = status::publications(team, agreement).await?.or_abort(404)?;

    Ok(inertia::render("domains/documents/Versions", props! { publications }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<NewPublication>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    let message = match ops::publish(team, agreement, form.bump, &user).await?.or_abort(404)? {
        Ok(published) => {
            let drafts = match (&published.collapses_from, &published.collapses_to) {
                (Some(from), Some(to)) if from != to => format!("{} drafts, {from} to {to}", published.collapsed_count),
                (Some(only), _) => format!("draft {only}"),
                _ => "no drafts".to_string(),
            };
            let changes = published.changes.len();
            match &published.previous {
                None => format!(
                    "Published {}, the first published version (collapsing {drafts}).",
                    published.number
                ),
                Some(previous) => format!(
                    "Published {}: {} change{} since {previous} (collapsing {drafts}).",
                    published.number,
                    changes,
                    if changes == 1 { "" } else { "s" },
                ),
            }
        }
        Err(refusal) => refusal.to_string(),
    };

    Ok(Redirect::back().with("status", message))
}

pub(super) async fn member_team(user: &User, agreement: Uuid) -> laravel::Result<Uuid> {
    let team = super::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(user, team).await?.or_abort(404)?;

    Ok(team)
}
