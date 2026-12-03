//! (ai) A clickable, non-saving mockup of the block editor, for trying the interaction design (drag handle and
//! menu, `@`/`{{` references, defined terms, printout view) before building the real editor. Nothing here writes.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::domains::users;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    users::admin::require_admin(&user)?;
    let blocks = crate::seeders::sample_blocks();

    Ok(inertia::render(
        "domains/design-language/EditorMockup",
        props! { blocks },
    ))
}
