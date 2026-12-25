//! (ai) An admin using the app as someone else, to see what they see (`/admin/users`, Impersonate). Outside production
//! only. The session remembers which admin is behind it; signing out ends it and returns to the admin's own account.

use laravel::auth::Auth;
use laravel::inertia::Inertia;
use laravel::prelude::*;

use super::{admin, verification_pages};
use crate::domains::documents;
use crate::models::User;

const KEY: &str = "impersonation";

/// (ai) Whether this environment offers it: the same rule as confirming an email without the link.
pub(super) fn available() -> bool {
    verification_pages::bypass_environment().is_some()
}

pub async fn store(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Params(account): Params<i64>,
    session: Session,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    if !available() {
        return Err(laravel::abort(404));
    }
    admin::require_admin(&user)?;
    let target = User::find_or_fail(account).await?;
    if target.id == user.id || target.disabled_at.is_some() || is_active(&session, &user) {
        return Ok(Redirect::back().with("warning", "You can't impersonate that account from here."));
    }

    auth.login(&target).await?;
    session.put(KEY, (user.id, target.id));
    inertia.clear_history();
    tracing::info!(admin = user.id, account = target.id, "Impersonation started");

    Ok(redirect!(documents::pages::index))
}

pub fn is_active(session: &Session, viewer: &User) -> bool {
    admin_behind(session, viewer).is_some()
}

/// (ai) The admin to return to. Only while the session is still signed in as the account they chose.
fn admin_behind(session: &Session, viewer: &User) -> Option<i64> {
    let (admin, account) = session.get::<(i64, i64)>(KEY)?;
    (account == viewer.id).then_some(admin)
}

/// (ai) A sign-in with a password is that person's own, whatever this browser's session did before.
pub(super) fn forget(session: &Session) {
    session.forget(KEY);
}

/// (ai) Ends it, back in the admin's own account. False when there was none, or that admin no longer has access: then
/// the caller signs out completely.
pub(super) async fn end(auth: &Auth<User>, session: &Session) -> laravel::Result<bool> {
    let Some(viewer) = auth.user().await? else {
        return Ok(false);
    };
    let Some(admin) = admin_behind(session, &viewer) else {
        return Ok(false);
    };
    let Some(admin) = User::find(admin).await? else {
        return Ok(false);
    };
    if !admin.is_admin || admin.disabled_at.is_some() {
        return Ok(false);
    }
    forget(session);
    auth.login(&admin).await?;
    tracing::info!(admin = admin.id, account = viewer.id, "Impersonation ended");

    Ok(true)
}
