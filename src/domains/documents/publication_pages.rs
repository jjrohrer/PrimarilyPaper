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
    #[validate(max_length(1000))]
    note: Option<String>,
}

/// (ai) An agreement's versions: what publishing would do now, and every published version with its net changes.
/// (ai) `?compare=1.0`: show everything that changed from that published version to the newest.
#[laravel::query]
pub struct VersionsQuery {
    compare: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Query(query): Query<VersionsQuery>,
) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let publications = status::publications(team, agreement, query.compare.as_deref())
        .await?
        .or_abort(404)?;

    let signed_version = crate::domains::signing::status::signed_version(agreement).await?;
    // (ai) Cover Page fields still blank in the newest draft: publishing them puts "not filled in" into what people
    // sign (a tester signed two such fields), so the page says so before publishing.
    let blank_fields: Vec<String> = status::current_in_team(team, agreement)
        .await?
        .map(|view| {
            view.sections
                .into_iter()
                .filter(|section| section.kind == super::blocks::BlockKind::Field && section.text.trim().is_empty())
                .filter_map(|section| section.heading)
                .collect()
        })
        .unwrap_or_default();

    // (ai) A copy of a previous agreement links to the comparison with it.
    let source = status::source_comparison(team, agreement)
        .await?
        .map(|comparison| (comparison.source_title, comparison.source_version));

    Ok(inertia::render(
        "domains/documents/Versions",
        props! { publications, signed_version, blank_fields, source },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
    Valid(form): Valid<NewPublication>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    let note = form
        .note
        .as_deref()
        .map(str::trim)
        .filter(|note| !note.is_empty())
        .map(str::to_string);
    let message = match ops::publish_with_note(team, agreement, form.bump, &user, note)
        .await?
        .or_abort(404)?
    {
        Ok(published) => {
            let changes = published.changes.len();
            match &published.previous {
                None => format!("Published version {}.", published.number),
                Some(previous) => format!(
                    "Published version {}: {} section{} changed since {previous}.",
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
