//! (ai) A published version's printout (`…/versions/{version}/printout`) and its exact text (`…/versions/{version}/text`).

use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::{PrintoutDto, pdf, status};
use crate::domains::counterparty::ReviewerKey;
use crate::domains::signing::SignerKey;
use crate::domains::{documents, teams};
use crate::models::User;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((agreement, version)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let printout = status::printout(team, agreement, version).await?.or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

/// (ai) `GET /agreements/{agreement}/comparison/pdf`: the whole agreement marked up against the previous one. A working
/// paper, not a copy of a version, so it isn't recorded as an issued file.
pub async fn redline_pdf(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<Download> {
    let team = member_team(&user, agreement).await?;
    let redline = documents::status::source_redline(team, agreement)
        .await?
        .or_abort(404)?;
    let name = format!("{} {} redline.pdf", redline.title, redline.version).replace(['/', '\\'], "-");

    Ok(Download::new(name, pdf::render_redline(&redline)?).content_type("application/pdf"))
}

/// (ai) A signed copy's printout, for the sender's team.
pub async fn signed(
    Authenticated(user): Authenticated<User>,
    Params((agreement, request)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Page> {
    let team = member_team(&user, agreement).await?;
    let printout = status::signed_printout(team, agreement, request).await?.or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

/// (ai) A signed copy's printout through a signer's emailed link.
pub async fn for_link(Params(token): Params<String>) -> laravel::Result<Page> {
    let printout = status::signer_printout(SignerKey::Token(&token)).await?.or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

/// (ai) A signed copy's printout from a signer's page in the app.
pub async fn for_signer(
    Authenticated(user): Authenticated<User>,
    Params(signer): Params<Uuid>,
) -> laravel::Result<Page> {
    let printout = status::signer_printout(SignerKey::Account(&user, signer))
        .await?
        .or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

/// (ai) The same printouts as PDFs made on the server, with the exact text attached inside.
pub async fn show_pdf(
    Authenticated(user): Authenticated<User>,
    Params((agreement, version)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Download> {
    let team = member_team(&user, agreement).await?;
    as_pdf(status::printout(team, agreement, version).await?.or_abort(404)?).await
}

pub async fn signed_pdf(
    Authenticated(user): Authenticated<User>,
    Params((agreement, request)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Download> {
    let team = member_team(&user, agreement).await?;
    as_pdf(status::signed_printout(team, agreement, request).await?.or_abort(404)?).await
}

pub async fn link_pdf(Params(token): Params<String>) -> laravel::Result<Download> {
    as_pdf(status::signer_printout(SignerKey::Token(&token)).await?.or_abort(404)?).await
}

pub async fn signer_pdf(
    Authenticated(user): Authenticated<User>,
    Params(signer): Params<Uuid>,
) -> laravel::Result<Download> {
    as_pdf(
        status::signer_printout(SignerKey::Account(&user, signer))
            .await?
            .or_abort(404)?,
    )
    .await
}

async fn as_pdf(printout: PrintoutDto) -> laravel::Result<Download> {
    let bytes = pdf::render(&printout)?;
    // (ai) Remember this exact file, so anyone holding it can check it wasn't changed (see `/verify/pdf/{sha256}`).
    super::ops::record_issued(&printout, &bytes).await?;
    let name = printout
        .text_name
        .strip_suffix(".txt")
        .map_or_else(|| format!("{}.pdf", printout.title), |stem| format!("{stem}.pdf"));

    Ok(Download::new(name, bytes).content_type("application/pdf"))
}

pub async fn text(
    Authenticated(user): Authenticated<User>,
    Params((agreement, version)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Download> {
    let team = member_team(&user, agreement).await?;
    let (name, contents) = status::text(team, agreement, version).await?.or_abort(404)?;

    Ok(Download::new(name, contents))
}

async fn member_team(user: &User, agreement: Uuid) -> laravel::Result<Uuid> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(user, team).await?.or_abort(404)?;

    Ok(team)
}

/// (ai) The version a reviewer is reviewing, as a printout, a PDF and the exact text: through their emailed link...
pub async fn review_link(Params(token): Params<String>) -> laravel::Result<Page> {
    let printout = status::reviewer_printout(ReviewerKey::Token(&token))
        .await?
        .or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

pub async fn review_link_pdf(Params(token): Params<String>) -> laravel::Result<Download> {
    as_pdf(
        status::reviewer_printout(ReviewerKey::Token(&token))
            .await?
            .or_abort(404)?,
    )
    .await
}

pub async fn review_link_text(Params(token): Params<String>) -> laravel::Result<Download> {
    let (name, contents) = status::reviewer_text(ReviewerKey::Token(&token)).await?.or_abort(404)?;

    Ok(Download::new(name, contents))
}

/// (ai) ...or from their account.
pub async fn review_account(
    Authenticated(user): Authenticated<User>,
    Params(invitation): Params<Uuid>,
) -> laravel::Result<Page> {
    let printout = status::reviewer_printout(ReviewerKey::Account(&user, invitation))
        .await?
        .or_abort(404)?;

    Ok(inertia::render("domains/verification/Printout", props! { printout }))
}

pub async fn review_account_pdf(
    Authenticated(user): Authenticated<User>,
    Params(invitation): Params<Uuid>,
) -> laravel::Result<Download> {
    as_pdf(
        status::reviewer_printout(ReviewerKey::Account(&user, invitation))
            .await?
            .or_abort(404)?,
    )
    .await
}

pub async fn review_account_text(
    Authenticated(user): Authenticated<User>,
    Params(invitation): Params<Uuid>,
) -> laravel::Result<Download> {
    let (name, contents) = status::reviewer_text(ReviewerKey::Account(&user, invitation))
        .await?
        .or_abort(404)?;

    Ok(Download::new(name, contents))
}
