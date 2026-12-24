//! (ai) A non-saving mockup of an engagement and an agreement's own page: its status, headlines, people and what to do
//! next around the agreement's text, which is read and edited in the same place. Sample data; nothing here writes.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::domains::users;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    users::admin::require_admin(&user)?;

    Ok(inertia::render(
        "domains/design-language/AgreementHomeMockup",
        props! {},
    ))
}
