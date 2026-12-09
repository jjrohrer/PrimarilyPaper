use laravel::db::Builder;
use laravel::str::Uuid;

use super::models::Version;
use super::{PublishedDto, VersionDto, VersionStatus, VersionableDto};

pub async fn latest(versionable: VersionableDto) -> laravel::Result<Option<VersionDto>> {
    Ok(latest_model(versionable).await?.map(Version::into_dto))
}

/// (ai) The version readers see: the newest published one. None until the first publish.
pub async fn latest_published(versionable: VersionableDto) -> laravel::Result<Option<VersionDto>> {
    Ok(latest_published_model(versionable).await?.map(Version::into_dto))
}

/// (ai) Every version of one thing, oldest first: drafts and published versions together.
pub async fn all(versionable: VersionableDto) -> laravel::Result<Vec<VersionDto>> {
    Ok(of(versionable)
        .order_by(Version::major.asc())
        .order_by(Version::minor.asc())
        .order_by(Version::build.asc())
        .order_by(Version::created_at.asc())
        .get()
        .await?
        .into_iter()
        .map(Version::into_dto)
        .collect())
}

pub async fn find(id: Uuid) -> laravel::Result<Option<VersionDto>> {
    Ok(Version::find(id).await?.map(Version::into_dto))
}

/// (ai) Published versions of one kind of thing whose content hashes to `hash`, oldest first, each with the id of
/// the thing it belongs to. Usually one; identical text published twice (or by two teams) gives more.
pub async fn published_with_hash(alias: &str, hash: &str) -> laravel::Result<Vec<(Uuid, VersionDto)>> {
    Ok(Version::query()
        .filter(Version::versionable_type.eq(alias))
        .filter(Version::content_hash.eq(hash))
        .filter(Version::status.eq(VersionStatus::Published))
        .order_by(Version::created_at.asc())
        .get()
        .await?
        .into_iter()
        .map(|version| (version.versionable_id, version.into_dto()))
        .collect())
}

/// (ai) Published versions whose text begins with this title line ("# Acme NDA\n"), newest first: the candidates a
/// copy with that title could be a version of.
pub async fn published_titled(alias: &str, title: &str) -> laravel::Result<Vec<(Uuid, VersionDto)>> {
    Ok(Version::query()
        .filter(Version::versionable_type.eq(alias))
        .filter(Version::status.eq(VersionStatus::Published))
        .filter(Version::canonical_text.starts_with(format!("# {title}\n")))
        .order_by(Version::created_at.desc())
        .limit(200)
        .get()
        .await?
        .into_iter()
        .map(|version| (version.versionable_id, version.into_dto()))
        .collect())
}

/// (ai) Every published version, newest first, each with the one before it and the drafts it collapses.
pub async fn published_history(versionable: VersionableDto) -> laravel::Result<Vec<PublishedDto>> {
    let published = of(versionable)
        .filter(Version::status.eq(VersionStatus::Published))
        .order_by(Version::major.asc())
        .order_by(Version::minor.asc())
        .get()
        .await?;

    let mut history = Vec::with_capacity(published.len());
    let mut previous: Option<VersionDto> = None;
    for version in published {
        let number = |id: Option<Uuid>| async move {
            match id {
                Some(id) => Ok::<_, laravel::Error>(Version::find(id).await?.map(|draft| draft.number())),
                None => Ok(None),
            }
        };
        let entry = PublishedDto {
            collapses_from: number(version.collapses_from_id).await?,
            collapses_to: number(version.collapses_to_id).await?,
            collapsed_count: version.collapsed_count,
            published_by: version.published_by,
            previous: previous.clone(),
            version: version.into_dto(),
        };
        previous = Some(entry.version.clone());
        history.push(entry);
    }
    history.reverse();

    Ok(history)
}

/// (ai) How many drafts are waiting to be published, and whether they change anything.
pub async fn unpublished(versionable: VersionableDto) -> laravel::Result<(usize, bool)> {
    let previous = latest_published_model(versionable).await?;
    let drafts = drafts_since(versionable, previous.as_ref()).await?;
    let changed = match (drafts.last(), &previous) {
        (Some(last), Some(previous)) => last.content_hash != previous.content_hash,
        (Some(_), None) => true,
        (None, _) => false,
    };

    Ok((drafts.len(), changed))
}

pub(super) async fn latest_model(versionable: VersionableDto) -> laravel::Result<Option<Version>> {
    newest_first(of(versionable)).first().await
}

pub(super) async fn latest_published_model(versionable: VersionableDto) -> laravel::Result<Option<Version>> {
    newest_first(of(versionable).filter(Version::status.eq(VersionStatus::Published)))
        .first()
        .await
}

/// (ai) Drafts made after `since` (or all drafts when nothing is published yet), oldest first.
pub(super) async fn drafts_since(
    versionable: VersionableDto,
    since: Option<&Version>,
) -> laravel::Result<Vec<Version>> {
    let mut drafts = of(versionable)
        .filter(Version::status.eq(VersionStatus::Draft))
        .order_by(Version::major.asc())
        .order_by(Version::minor.asc())
        .order_by(Version::build.asc())
        .get()
        .await?;
    if let Some(since) = since {
        drafts.retain(|draft| (draft.major, draft.minor, draft.build) > (since.major, since.minor, since.build));
    }

    Ok(drafts)
}

fn of(versionable: VersionableDto) -> Builder<Version> {
    Version::query()
        .filter(Version::versionable_type.eq(versionable.alias))
        .filter(Version::versionable_id.eq(versionable.id))
}

fn newest_first(query: Builder<Version>) -> Builder<Version> {
    query
        .order_by(Version::major.desc())
        .order_by(Version::minor.desc())
        .order_by(Version::build.desc())
}
