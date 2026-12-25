use laravel::auth::{Auth, EmailVerification, Passwords};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use super::{impersonation_pages, ops};
use crate::domains::{documents, templates};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("domains/users/Login", props! {})
}

pub async fn login(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());
    rate_limit::check(&key, limit).await??;

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };
    if user.disabled_at.is_some() {
        invalid!(email => "This account has been disabled.");
    }

    rate_limit::clear(&key).await?;
    impersonation_pages::forget(&session);
    auth.login(&user).remember(login.remember).await?;

    Ok(Redirect::intended(documents::pages::index, ()))
}

#[laravel::query]
pub struct Chosen {
    template: Option<String>,
}

/// (ai) `/register?template=<slug>`: a form chosen on the home page opens after sign-up and verification. The
/// framework's `Redirect::intended` (used on verify and sign-in) reads the page from `url.intended`.
pub async fn show_register(session: Session, Query(Chosen { template }): Query<Chosen>) -> laravel::Result<Page> {
    if let Some(slug) = template
        && templates::status::preview(&slug)?.is_some()
    {
        session.put("url.intended", format!("/templates/{slug}"));
    }

    Ok(inertia::render("domains/users/Register", props! {}))
}

pub async fn register(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<SignUp>,
) -> laravel::Result<Redirect> {
    let user = ops::register(&form.name, &form.email, &form.password).await?;
    auth.login(&user).await?;
    verification.send_link(&user).await?;

    Ok(redirect!(super::verification_pages::notice))
}

pub async fn logout(auth: Auth<User>, session: Session, inertia: Inertia) -> laravel::Result<Redirect> {
    if impersonation_pages::end(&auth, &session).await? {
        inertia.clear_history();
        return Ok(redirect!(super::admin::index).with("status", "Impersonation ended."));
    }
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}

pub async fn show_forgot_password() -> Page {
    inertia::render("domains/users/ForgotPassword", props! {})
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a reset link."))
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render(
        "domains/users/ResetPassword",
        props! { "token" => token, "email" => email },
    )
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(show_login).with("status", "Your password has been reset. Sign in with it."))
}
