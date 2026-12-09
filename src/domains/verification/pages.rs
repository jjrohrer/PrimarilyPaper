//! (ai) The public verify page (`/verify/{hash}`, and `/verify` to type one in). No account needed.

use laravel::auth::Auth;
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
/// `?text=<fingerprint>` also says whether we issued a different file for that same text since we started keeping
/// the register: then this one was re-saved, printed again, or redrawn.
pub async fn issued(
    Params(sha256): Params<String>,
    Query(query): Query<IssuedQuery>,
) -> laravel::Result<Json<super::IssuedPdfDto>> {
    Ok(Json(status::issued(&sha256, query.text.as_deref()).await?))
}

#[laravel::query]
pub struct IssuedQuery {
    text: Option<String>,
}

/// (ai) A copy's title and the fingerprints of its parts (never its text), to diagnose.
#[laravel::query]
pub struct CopyFingerprints {
    title: Option<String>,
    full: Option<String>,
    words: Option<String>,
    head: Option<String>,
    cover: Option<String>,
    changes: Option<String>,
    terms: Option<String>,
    credit: Option<String>,
}

/// (ai) `GET /verify/diagnose`: where a copy differs from the published versions of the agreement it names, and how
/// worried to be. Anyone gets the verdict; a signed-in party also gets the matching text to see the words.
pub async fn diagnose(
    auth: Auth<User>,
    Query(copy): Query<CopyFingerprints>,
) -> laravel::Result<Json<super::DiagnosisDto>> {
    let viewer: Option<User> = auth.user().await?;
    let clip =
        |value: &Option<String>, most: usize| value.as_deref().unwrap_or("").chars().take(most).collect::<String>();
    let (title, full, words) = (clip(&copy.title, 300), clip(&copy.full, 64), clip(&copy.words, 64));
    let head = clip(&copy.head, 200);
    let diagnosis = status::diagnose(
        status::CopyParts {
            title: &title,
            full: &full,
            words: &words,
            head: &head,
            cover: copy.cover.as_deref().unwrap_or(""),
            changes: copy.changes.as_deref().unwrap_or(""),
            terms: copy.terms.as_deref().unwrap_or(""),
            credit: copy.credit.as_deref().unwrap_or(""),
        },
        viewer.as_ref(),
    )
    .await?;
    Ok(Json(diagnosis))
}
