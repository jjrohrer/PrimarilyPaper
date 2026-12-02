use laravel::prelude::*;
use laravel::str::Uuid;

use super::pages::member_team;
use super::{SuggestionRefusal, ops};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewComment {
    #[validate(required, max_length(4000))]
    body: String,
}

/// (ai) A person's comment on a suggestion cluster; AIs read it with list_suggestions.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((agreement, cluster)): Params<(Uuid, Uuid)>,
    Valid(form): Valid<NewComment>,
) -> laravel::Result<Redirect> {
    let team = member_team(&user, agreement).await?;

    Ok(
        match ops::comment(team, agreement, cluster, &user.name, &form.body).await? {
            Ok(_) => Redirect::back().with("status", "Comment added. AIs see it through list_suggestions."),
            Err(SuggestionRefusal::NotFound) => return Err(laravel::abort(404)),
            Err(refusal) => Redirect::back().with("status", refusal.to_string()),
        },
    )
}
