use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::publication_pages::member_team;
use super::{ops, status};
use crate::domains::{counterparty, engagements, imports, signing, teams};
use crate::models::User;

/// (ai) Home after signing in: the current team's agreements.
#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let team = teams::status::current_team(&user).await?;
    let (agreements, archived, signatures, engagements, imported) = match &team {
        Some(team) => (
            status::list_for_team(team.id).await?,
            status::archived_for_team(team.id).await?,
            signing::status::states_for(team.id).await?,
            engagements::status::list_for_team(team.id).await?,
            imports::status::checked_for_team(team.id).await?,
        ),
        None => Default::default(),
    };
    let to_sign = signing::status::waiting_for(&user).await?;
    let to_review = counterparty::status::waiting_for(&user).await?;
    // (ai) Agreements other teams asked this person about, so the other side can follow a deal after answering.
    let mut shared = counterparty::status::shared_with(&user).await?;
    shared.extend(signing::status::shared_with(&user).await?);
    shared.sort_by_key(|each| std::cmp::Reverse(each.at));

    Ok(inertia::render(
        "domains/documents/Index",
        props! { agreements, archived, signatures, engagements, imported, to_sign, to_review, shared },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Rename {
    #[validate(required, max_length(200))]
    name: String,
}

/// (ai) `PUT /agreements/{agreement}`: renames it (its list name and its title line), saved as a draft.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<Rename>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    let name = form.name.trim();
    ops::rename(team, agreement, &user, name).await?.or_abort(404)?;

    Ok(Redirect::back().with("status", format!("Renamed to “{name}”.")))
}
