use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{ops, status};
use crate::models::User;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let items = status::recent(&user, 50).await?;

    Ok(inertia::render("domains/inbox/Index", props! { items }))
}

/// (ai) Opening a note marks it read and goes where it points (or back to the inbox).
pub async fn update(Authenticated(user): Authenticated<User>, Params(item): Params<Uuid>) -> laravel::Result<Redirect> {
    let link = ops::open(&user, item).await?.or_abort(404)?;

    Ok(match link {
        Some(path) if path.starts_with('/') && !path.starts_with("//") => Redirect::to(path),
        _ => Redirect::back(),
    })
}

pub async fn read_all(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    ops::mark_all_read(&user).await?;

    Ok(Redirect::back())
}
