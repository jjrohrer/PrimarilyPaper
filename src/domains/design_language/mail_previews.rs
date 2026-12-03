//! (ai) Every email the app sends, rendered with sample data, so the emails can be checked (and screenshotted) like
//! any other screen. Admin-only; nothing is sent.

use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::inertia::{self, Page, props};
use laravel::mail::{self, Email};
use laravel::prelude::*;
use laravel::url;
use serde::Serialize;

use crate::domains::users;
use crate::models::User;

#[derive(Serialize)]
struct PreviewDto {
    slug: &'static str,
    name: &'static str,
    subject: String,
}

const SLUGS: [(&str, &str); 2] = [
    (
        "verify-email",
        "Verify your email (sent at sign-up and after changing your email)",
    ),
    (
        "reset-password",
        "Reset your password (sent from “Forgot your password?”)",
    ),
];

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    users::admin::require_admin(&user)?;
    let mut previews = Vec::new();
    for (slug, name) in SLUGS {
        previews.push(PreviewDto {
            slug,
            name,
            subject: sample(slug)?.subject().to_string(),
        });
    }

    Ok(inertia::render(
        "domains/design-language/MailPreviews",
        props! { previews },
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(slug): Params<String>) -> laravel::Result<Email> {
    users::admin::require_admin(&user)?;
    if !SLUGS.iter().any(|(known, _)| *known == slug) {
        return Err(laravel::abort(404));
    }

    sample(&slug)
}

fn sample(slug: &str) -> laravel::Result<Email> {
    match slug {
        "reset-password" => mail::render(ResetPasswordEmail {
            url: url::to("/reset-password/sample-token?email=sam%40example.com"),
            token: "sample-token".to_string(),
        }),
        _ => mail::render(VerificationEmail {
            url: url::to("/verify-email/1/sample?expires=0&signature=sample"),
        }),
    }
}
