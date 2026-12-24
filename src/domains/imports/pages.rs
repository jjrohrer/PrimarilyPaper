use laravel::http::{Download, UploadedFile};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use super::convert::{self, Format};
use super::{OriginalLineDto, ops, status};
use crate::domains::engagements::{self, Choice};
use crate::domains::{documents, teams};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Import {
    // (ai) The name only picks the file in the browser's chooser; what the file really is comes from its contents.
    #[validate(required, extensions("docx", "pdf"), max_kilobytes(15360))]
    file: UploadedFile,
    #[validate(max_length(200))]
    name: Option<String>,
    engagement: Option<String>,
    #[validate(max_length(200))]
    new_engagement: Option<String>,
}

/// (ai) `POST /imports`: an old contract in, a new agreement out (with the file kept as its original), then the
/// editor to check the conversion.
pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<Import>) -> laravel::Result<Redirect> {
    let team = teams::status::current_team(&user).await?.or_abort(409)?;
    let Some(choice) = Choice::from_form(
        form.engagement.as_deref().unwrap_or_default(),
        form.new_engagement.as_deref().unwrap_or_default(),
    ) else {
        invalid!(new_engagement => "Name the new engagement.");
    };
    let Ok(engagement) = engagements::ops::resolve(team.id, choice).await? else {
        invalid!(engagement => "Choose one of your engagements.");
    };
    let bytes = form.file.bytes().await?.to_vec();
    let agreement = match ops::import(
        &user,
        team.id,
        form.file.client_name(),
        bytes,
        form.name.as_deref(),
        engagement,
    )
    .await?
    {
        Ok(agreement) => agreement,
        Err(problem) => invalid!(file => problem.to_string()),
    };

    Ok(Redirect::to(format!("/agreements/{agreement}/edit")).with(
        "status",
        "Imported. Check the text against the original, then mark it as checked.",
    ))
}

/// (ai) `GET /agreements/{agreement}/original`: the file exactly as it was uploaded.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<Download> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let (name, format, contents) = status::file_of(team, agreement).await?.or_abort(404)?;

    Ok(Download::new(name, contents).content_type(format))
}

/// (ai) `GET /agreements/{agreement}/original/view`: an original PDF shown in the page beside its conversion. A Word
/// file can't be shown by a browser, so it isn't served here.
pub async fn view(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<Download> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let (name, format, contents) = status::file_of(team, agreement).await?.or_abort(404)?;
    if format != Format::Pdf.content_type() {
        return Err(laravel::abort(404));
    }

    Ok(Download::new(name, contents)
        .content_type(format)
        .with_header("content-disposition", "inline"))
}

/// (ai) `GET /agreements/{agreement}/original/lines`: the original's text, line by line, to check a conversion against.
pub async fn lines(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<Json<Vec<OriginalLineDto>>> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let (_, _, contents) = status::file_of(team, agreement).await?.or_abort(404)?;

    Ok(Json(convert::original_lines(&contents).unwrap_or_default()))
}

/// (ai) `PUT /agreements/{agreement}/original`: marks the conversion as checked against the original.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    let version = ops::mark_checked(team, agreement, &user).await?.or_abort(404)?;
    let version = version.strip_suffix(".0").unwrap_or(&version);

    Ok(Redirect::back().with(
        "status",
        format!("Marked as checked: version {version} is the record of the original. Start the new agreement from it."),
    ))
}

/// (ai) `DELETE /agreements/{agreement}/original/check`: a conversion error turned up after checking; edit it again.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(agreement): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let team = documents::status::team_of_document(agreement).await?.or_abort(404)?;
    teams::status::role_in(&user, team).await?.or_abort(404)?;
    ops::reopen(team, agreement).await?.then_some(()).or_abort(404)?;

    Ok(Redirect::back().with(
        "status",
        "Open for corrections. Mark it as checked again when it matches the original.",
    ))
}
