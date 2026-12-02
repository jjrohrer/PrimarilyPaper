use laravel::model::create;

use super::models::Version;
use super::{NewVersionDto, VersionBump, VersionDto, VersionStatus, VersionableDto, status};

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
    })
    .await?;

    Ok(version.into_dto())
}
