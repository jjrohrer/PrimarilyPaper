//! (ai) The public verify page (`/verify/{hash}`, and `/verify` to type one in). No account needed.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::status;

pub async fn index() -> laravel::Result<Page> {
    let verify: Option<super::VerifyDto> = None;

    Ok(inertia::render("domains/verification/Verify", props! { verify }))
}

pub async fn show(Params(hash): Params<String>) -> laravel::Result<Page> {
    let verify = status::verify(&hash).await?;

    Ok(inertia::render("domains/verification/Verify", props! { verify }))
}
