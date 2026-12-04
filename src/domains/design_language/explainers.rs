//! (ai) Candidate infographics explaining agreements on standard terms (use the standard unedited, fill in a Cover
//! Page, put differences in Changes), side by side so one can be chosen. Static; nothing here reads or writes data.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::domains::users;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    users::admin::require_admin(&user)?;

    Ok(inertia::render("domains/design-language/Explainers", props! {}))
}
