//! (ai) The public verify page (`/verify/{hash}`, and `/verify` to type one in). No account needed.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::status;
use crate::domains::templates;
use crate::models::User;

pub async fn index() -> laravel::Result<Page> {
    let verify: Option<super::VerifyDto> = None;
    let standards = templates::status::all()?;

    Ok(inertia::render(
        "domains/verification/Verify",
        props! { verify, standards },
    ))
}

pub async fn show(Params(hash): Params<String>, request: Request) -> laravel::Result<Page> {
    let viewer: Option<User> = request.user().await?;
    let verify = status::verify(&hash, viewer.as_ref()).await?;
    // (ai) The published standards, so a dropped PDF's Standard Terms can be named in the browser.
    let standards = templates::status::all()?;

    Ok(inertia::render(
        "domains/verification/Verify",
        props! { verify, standards },
    ))
}

/// (ai) `GET /verify/check_pdf.py`: the open-source checker the PDFs point to, as a plain download.
pub async fn checker() -> laravel::http::Download {
    laravel::http::Download::new("check_pdf.py", include_str!("../../../resources/checker/check_pdf.py"))
        .content_type("text/x-python; charset=utf-8")
}

/// (ai) `GET /verify/pdf/{sha256}`: is this exact PDF file one we issued? JSON for the verify page and check_pdf.py.
pub async fn issued(Params(sha256): Params<String>) -> laravel::Result<Json<super::IssuedPdfDto>> {
    Ok(Json(status::issued(&sha256).await?))
}
