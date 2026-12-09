use laravel::prelude::*;
use laravel::str::Uuid;

use super::pages::{DecisionForm, decide, member_team};
use super::status;
use crate::models::User;

/// (ai) Accept or reject every open suggestion in a cluster at once.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((agreement, cluster)): Params<(Uuid, Uuid)>,
    Valid(form): Valid<DecisionForm>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;
    let open = status::open_in_cluster(agreement, cluster).await?;
    if open.is_empty() {
        return Ok(Redirect::back().with("status", "Nothing left to decide in that cluster."));
    }

    decide(&user, team, agreement, &open, form.decision, form.reason.as_deref()).await
}
