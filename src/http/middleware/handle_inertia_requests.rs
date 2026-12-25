use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::domains::{engagements, inbox, teams, users};
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let (viewer, current_team, teams, inbox_unread) = match &user {
            Some(user) => (
                Some(users::status::viewer(user)),
                teams::status::current_team(user).await?,
                teams::status::teams_of(user).await?,
                inbox::status::unread_count(user).await?,
            ),
            None => (None, None, Vec::new(), 0),
        };

        let workspace = match &current_team {
            Some(team) => engagements::workspace::enter(request, team.id).await?,
            None => None,
        };

        let impersonating = match (&user, request.session()) {
            (Some(user), Ok(session)) => users::impersonation_pages::is_active(session, user),
            _ => false,
        };

        Ok(props! {
            name => crate::config::product_name(),
            session_minutes => users::session_pages::session_minutes(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            warning => request.session().ok().and_then(|session| session.get::<String>("warning")),
            viewer => viewer,
            impersonating => impersonating,
            current_team => current_team,
            teams => teams,
            workspace => workspace,
            inbox_unread => inbox_unread,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
