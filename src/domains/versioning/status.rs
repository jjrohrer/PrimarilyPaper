use laravel::str::Uuid;

use super::models::Version;
use super::{VersionDto, VersionableDto};

pub async fn latest(versionable: VersionableDto) -> laravel::Result<Option<VersionDto>> {
    Ok(latest_model(versionable).await?.map(Version::into_dto))
}

pub async fn find(id: Uuid) -> laravel::Result<Option<VersionDto>> {
    Ok(Version::find(id).await?.map(Version::into_dto))
}

pub(super) async fn latest_model(versionable: VersionableDto) -> laravel::Result<Option<Version>> {
    Version::query()
        .filter(Version::versionable_type.eq(versionable.alias))
        .filter(Version::versionable_id.eq(versionable.id))
        .order_by(Version::major.desc())
        .order_by(Version::minor.desc())
        .order_by(Version::build.desc())
        .first()
        .await
}
