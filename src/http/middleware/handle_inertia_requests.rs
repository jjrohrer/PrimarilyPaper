use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::domains::{teams, users};
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let (viewer, current_team, teams) = match &user {
            Some(user) => (
                Some(users::status::viewer(user)),
                teams::status::current_team(user).await?,
                teams::status::teams_of(user).await?,
            ),
            None => (None, None, Vec::new()),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            warning => request.session().ok().and_then(|session| session.get::<String>("warning")),
            viewer => viewer,
            current_team => current_team,
            teams => teams,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
