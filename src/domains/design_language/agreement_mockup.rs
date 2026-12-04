//! (ai) A non-saving mockup of an agreement built on standard terms: a Cover Page you fill in, the standard terms
//! used exactly as published (never edited), and a list of changes that win over them. For deciding the page's
//! design before building it. Nothing here writes.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::domains::{templates, users};
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    users::admin::require_admin(&user)?;
    let preview = templates::status::preview("common-paper-cloud-service-agreement")?.or_abort(404)?;

    Ok(inertia::render(
        "domains/design-language/AgreementMockup",
        props! { preview },
    ))
}
