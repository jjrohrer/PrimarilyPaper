//! (ai) The public verify page (`/verify/{hash}`, and `/verify` to type one in). No account needed.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::status;
use crate::models::User;

pub async fn index() -> laravel::Result<Page> {
    let verify: Option<super::VerifyDto> = None;

    Ok(inertia::render("domains/verification/Verify", props! { verify }))
}

pub async fn show(Params(hash): Params<String>, request: Request) -> laravel::Result<Page> {
    let viewer: Option<User> = request.user().await?;
    let verify = status::verify(&hash, viewer.as_ref()).await?;

    Ok(inertia::render("domains/verification/Verify", props! { verify }))
}

/// (ai) `GET /verify/check_pdf.py`: the open-source checker the PDFs point to, as a plain download.
pub async fn checker() -> laravel::http::Download {
    laravel::http::Download::new("check_pdf.py", include_str!("../../../resources/checker/check_pdf.py"))
        .content_type("text/x-python; charset=utf-8")
}
