use laravel::str::Uuid;

use super::OriginalDto;
use super::models::Original;
use crate::models::User;

/// (ai) The original an agreement was converted from; None for an agreement started in the app.
pub async fn original_of(document_id: Uuid) -> laravel::Result<Option<OriginalDto>> {
    let Some(original) = Original::query()
        .filter(Original::document_id.eq(document_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let uploaded_by = User::find(original.uploaded_by).await?.map(|user| user.name);
    let checked_by = match original.checked_by {
        Some(id) => User::find(id).await?.map(|user| user.name),
        None => None,
    };

    Ok(Some(OriginalDto {
        file_name: original.file_name,
        format: original.format,
        size: original.size,
        sha256: original.sha256,
        uploaded_by,
        uploaded_at: original.created_at,
        checked_by,
        checked_at: original.checked_at,
    }))
}

/// (ai) Whether this agreement is a checked conversion: the record of an original contract, which stays as it is.
pub async fn is_checked(document_id: Uuid) -> laravel::Result<bool> {
    Ok(Original::query()
        .filter(Original::document_id.eq(document_id))
        .first()
        .await?
        .is_some_and(|original| original.checked_at.is_some()))
}

/// (ai) Which of the team's agreements were imported, and whether each conversion has been checked.
pub async fn checked_for_team(team_id: Uuid) -> laravel::Result<std::collections::HashMap<Uuid, bool>> {
    Ok(Original::query()
        .filter(Original::team_id.eq(team_id))
        .get()
        .await?
        .into_iter()
        .map(|original| (original.document_id, original.checked_at.is_some()))
        .collect())
}

/// (ai) The original's file name and bytes, for the team that owns the agreement.
pub async fn file_of(team_id: Uuid, document_id: Uuid) -> laravel::Result<Option<(String, String, Vec<u8>)>> {
    Ok(Original::query()
        .filter(Original::document_id.eq(document_id))
        .filter(Original::team_id.eq(team_id))
        .first()
        .await?
        .map(|original| (original.file_name, original.format, original.contents)))
}
