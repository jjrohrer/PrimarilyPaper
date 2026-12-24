//! (ai) Design language: the one page that shows every reusable UI component from `resources/js/ui` with
//! sample data, so screens are assembled from the same parts and look like one product.

pub mod agreement_home_mockup;
pub mod agreement_mockup;
pub mod editor_mockup;
pub mod explainers;
pub mod mail_previews;
pub mod manifest;

use laravel::inertia::{self, Page, props};

use laravel::prelude::*;

use crate::domains::{hashing, users};
use crate::models::User;

const SAMPLE_HASH: &str = "445344e24efba6d8fa0b89fdac35664c192caa4e1a439eb7ef5447886ce7c5cd";

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    users::admin::require_admin(&user)?;
    let fingerprint = hashing::fingerprint(SAMPLE_HASH);

    Ok(inertia::render(
        "domains/design-language/Showcase",
        props! { fingerprint },
    ))
}
