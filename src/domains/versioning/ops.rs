use laravel::model::create;

use super::models::Version;
use super::{
    NewVersionDto, PublishBump, PublishRefusal, PublishedDto, VersionBump, VersionDto, VersionStatus, VersionableDto,
    status,
};

/// (ai) Saves the next draft. The first version of anything is 0.1.0; later ones bump from the newest.
pub async fn save_draft(
    versionable: VersionableDto,
    bump: VersionBump,
    new_version: NewVersionDto,
) -> laravel::Result<VersionDto> {
    let (major, minor, build) = match status::latest_model(versionable).await? {
        None => (0, 1, 0),
        Some(latest) => match bump {
            VersionBump::Build => (latest.major, latest.minor, latest.build + 1),
            VersionBump::Minor => (latest.major, latest.minor + 1, 0),
            VersionBump::Major => (latest.major + 1, 0, 0),
        },
    };

    let version = create!(Version {
        versionable_type: versionable.alias,
        versionable_id: versionable.id,
        major,
        minor,
        build,
        status: VersionStatus::Draft,
        snapshot: new_version.snapshot,
        canonical_text: new_version.canonical_text,
        content_hash: new_version.content_hash,
        author_id: new_version.author_id,
        summary: new_version.summary,
        proposed_by: new_version.proposed_by,
    })
    .await?;

    Ok(version.into_dto())
}

/// (ai) Publishes the newest draft as one version that stands for every draft since the last publish. The
/// published copy carries the same snapshot and hash; it is numbered 1.0.0 the first time, then by `bump`.
pub async fn publish(
    versionable: VersionableDto,
    bump: PublishBump,
    publisher: i64,
    note: Option<String>,
) -> laravel::Result<Result<PublishedDto, PublishRefusal>> {
    let Some(latest) = status::latest_model(versionable).await? else {
        return Ok(Err(PublishRefusal::Empty));
    };
    let previous = status::latest_published_model(versionable).await?;
    let drafts = status::drafts_since(versionable, previous.as_ref()).await?;

    if let Some(previous) = &previous {
        let number = format!("{}.{}", previous.major, previous.minor);
        if latest.status == VersionStatus::Published || drafts.is_empty() {
            return Ok(Err(PublishRefusal::NoDrafts(number)));
        }
        if latest.content_hash == previous.content_hash {
            return Ok(Err(PublishRefusal::NoNetChange(number)));
        }
    }

    let (major, minor) = match (&previous, bump) {
        (None, _) => (1, 0),
        (Some(previous), PublishBump::Minor) => (previous.major, previous.minor + 1),
        (Some(previous), PublishBump::Major) => (previous.major + 1, 0),
    };
    let (first, last) = (drafts.first(), drafts.last());

    let published = create!(Version {
        versionable_type: versionable.alias,
        versionable_id: versionable.id,
        major,
        minor,
        build: 0,
        status: VersionStatus::Published,
        snapshot: latest.snapshot.clone(),
        canonical_text: latest.canonical_text.clone(),
        content_hash: latest.content_hash.clone(),
        collapses_from_id: first.map(|draft| draft.id),
        collapses_to_id: last.map(|draft| draft.id),
        collapsed_count: drafts.len() as i32,
        published_by: Some(publisher),
        summary: Some(format!("Published {major}.{minor}")),
        note,
    })
    .await?;

    Ok(Ok(PublishedDto {
        collapses_from: first.map(Version::number),
        collapses_to: last.map(Version::number),
        collapsed_count: published.collapsed_count,
        published_by: published.published_by,
        previous: previous.map(Version::into_dto),
        version: published.into_dto(),
    }))
}
