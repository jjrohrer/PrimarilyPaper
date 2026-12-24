//! (ai) The engagement someone is working in. Opening an engagement, or an agreement filed in one, enters it; it then
//! stays through the pages in between (templates, inbox) until they open the full list of agreements or something
//! filed elsewhere. The session carries it from page to page; a form always sends the engagement its own page showed,
//! so a second tab in another engagement can't redirect it.

use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use super::{EngagementDto, status};
use crate::domains::documents;

const KEY: &str = "engagement";

/// (ai) What the bar under the navigation says. `engagement` is None for an agreement that isn't in one.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WorkspaceDto {
    pub engagement: Option<EngagementDto>,
}

/// (ai) Where the page being opened sits, in the current team; None when it has nothing to do with engagements (someone
/// else's agreement to sign, or a team that has none).
pub async fn enter(request: &Request, team_id: Uuid) -> laravel::Result<Option<WorkspaceDto>> {
    let path: Vec<&str> = request.path().trim_matches('/').split('/').collect();
    let within = |engagement: EngagementDto| WorkspaceDto {
        engagement: Some(engagement),
    };
    let (entered, workspace) = match path.as_slice() {
        ["agreements"] => (None, None),
        ["agreements", id, ..] => {
            let Ok(id) = id.parse() else { return Ok(None) };
            let Some((team, engagement)) = documents::status::placement(id).await? else {
                return Ok(None);
            };
            if team != Some(team_id) {
                return Ok(None);
            }
            match engagement {
                Some(id) => match status::in_team(team_id, id).await? {
                    Some(engagement) => (Some(id), Some(within(engagement))),
                    None => (None, None),
                },
                None if status::list_for_team(team_id).await?.is_empty() => (None, None),
                None => (None, Some(WorkspaceDto { engagement: None })),
            }
        }
        ["engagements", id] => {
            let Ok(id) = id.parse() else { return Ok(None) };
            match status::in_team(team_id, id).await? {
                Some(engagement) => (Some(id), Some(within(engagement))),
                None => return Ok(None),
            }
        }
        ["templates" | "inbox" | "teams" | "verify" | "profile", ..] => {
            let Some(id) = request.session()?.get::<Uuid>(KEY) else {
                return Ok(None);
            };
            return Ok(status::in_team(team_id, id).await?.map(within));
        }
        _ => return Ok(None),
    };

    // (ai) Only opening a page moves you: a form, or a tab refreshing part of itself in the background, doesn't.
    if request.method() == "GET" && request.header("X-Inertia-Partial-Component").is_none() {
        match entered {
            Some(id) => request.session()?.put(KEY, id),
            None => request.session()?.forget(KEY),
        }
    }

    Ok(workspace)
}
