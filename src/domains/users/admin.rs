use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{impersonation_pages, ops, status};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct AccountChange {
    #[serde(default)]
    disabled: Option<bool>,
    #[serde(default)]
    is_admin: Option<bool>,
}

pub async fn index(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    require_admin(&user)?;
    let accounts = status::all_accounts().await?;

    let can_impersonate = impersonation_pages::available() && !impersonation_pages::is_active(&session, &user);

    Ok(inertia::render(
        "domains/users/AdminIndex",
        props! { accounts, can_impersonate },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(account): Params<i64>,
    Valid(change): Valid<AccountChange>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let mut target = User::find_or_fail(account).await?;

    let mut allowed = true;
    if let Some(disabled) = change.disabled {
        allowed &= ops::set_disabled(&user, &mut target, disabled).await?;
    }
    if let Some(is_admin) = change.is_admin {
        allowed &= ops::set_admin(&user, &mut target, is_admin).await?;
    }
    if !allowed {
        return Ok(Redirect::back().with("status", "You can't change your own admin access or disable yourself."));
    }

    Ok(Redirect::back().with("status", format!("Updated {}.", target.email)))
}

pub fn require_admin(user: &User) -> laravel::Result<()> {
    if user.is_admin {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}
