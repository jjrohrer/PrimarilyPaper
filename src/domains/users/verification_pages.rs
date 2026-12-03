//! (ai) Email verification: the "check your inbox" page, sending a fresh link, and the link itself. The app waits
//! for a verified email before showing agreements, teams or tokens (`RequireVerifiedEmail` in the routes).

use laravel::auth::{EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::domains::documents;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn notice(Authenticated(user): Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(documents::pages::index, ()).into_response();
    }

    inertia::render("domains/users/VerifyEmail", props! { "email" => &user.email }).into_response()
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
