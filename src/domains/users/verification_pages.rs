//! (ai) Email verification: the "check your inbox" page, sending a fresh link, and the link itself. The app waits
//! for a verified email before showing agreements, teams or tokens (`RequireVerifiedEmail` in the routes).

use laravel::auth::{EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::domains::{documents, users};
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn notice(Authenticated(user): Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(documents::pages::index, ()).into_response();
    }

    inertia::render(
        "domains/users/VerifyEmail",
        props! { "email" => &user.email, "bypass" => bypass_environment() },
    )
    .into_response()
}

/// (ai) Outside production (a preview or staging copy, or a developer's machine), the environment's name, which also
/// turns on "confirm without the email" for testing. None in production, where the emailed link is the only way.
pub(super) fn bypass_environment() -> Option<String> {
    bypass_for(laravel::config().app.env.as_str())
}

/// (ai) The rule behind `bypass_environment`, by `APP_ENV` name (tests can't boot the app as production).
pub fn bypass_for(environment: &str) -> Option<String> {
    (environment != "production").then(|| environment.to_string())
}

/// (ai) `POST /verify-email/bypass`: confirms the email without the link, for test accounts outside production.
pub async fn bypass(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    bypass_environment().or_abort(404)?;
    if !user.has_verified_email() {
        users::ops::confirm_email_without_link(&mut user).await?;
    }

    Ok(Redirect::intended(documents::pages::index, ())
        .with("status", "Email confirmed without the link (preview only)."))
}

pub async fn resend(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(documents::pages::index, ()));
    }
    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", format!("We've sent a new link to {}.", user.email)))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(redirect!(notice).with(
                "warning",
                "That link has expired or was for a different address. Send yourself a new one below.",
            ));
        }
        return Err(error);
    }

    Ok(Redirect::intended(documents::pages::index, ()).with("status", "Thanks, your email is confirmed."))
}
