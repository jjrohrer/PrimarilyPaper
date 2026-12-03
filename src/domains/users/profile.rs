use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{ops, status};
use crate::domains::{access, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileForm {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordForm {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TokenForm {
    #[validate(required, max_length(100))]
    name: String,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tokens = access::status::tokens_of(&user).await?;
    let teams = teams::status::teams_of(&user).await?;
    let profile = status::viewer(&user);
    let mcp_url = format!("{}/api/mcp", laravel::config().app.url.trim_end_matches('/'));

    Ok(inertia::render(
        "domains/users/Profile",
        props! { profile, tokens, teams, mcp_url },
    ))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<ProfileForm>,
) -> laravel::Result<Redirect> {
    let taken = User::query()
        .filter(User::email.eq(form.email.as_str()))
        .filter(User::id.ne(user.id))
        .exists()
        .await?;
    if taken {
        laravel::validation::invalid!(email => "That email address is already in use.");
    }
    if ops::update_profile(&mut user, form.name.trim(), &form.email).await? {
        verification.send_link(&user).await?;
        return Ok(Redirect::back().with(
            "status",
            format!("Profile saved. We've sent a link to {} to confirm it.", user.email),
        ));
    }

    Ok(Redirect::back().with("status", "Profile saved."))
}

pub async fn update_password(auth: Auth<User>, Valid(form): Valid<PasswordForm>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "Password changed. Your other devices are signed out."))
}

/// (ai) Issues an MCP token for the current team and shows it once, with the command that connects Claude Code.
pub async fn store_token(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<TokenForm>,
) -> laravel::Result<Redirect> {
    let team = teams::status::current_team(&user).await?.or_abort(409)?;
    let issued = access::ops::issue_token(&user, team.id, form.name.trim()).await?;
    inertia::flash("issued_token", issued)?;

    Ok(Redirect::back())
}

pub async fn destroy_token(
    Authenticated(user): Authenticated<User>,
    Params(token): Params<Uuid>,
) -> laravel::Result<Redirect> {
    access::ops::revoke(&user, token).await?;

    Ok(Redirect::back().with("status", "Token revoked."))
}
