use laravel::str::Uuid;

use super::EngagementDto;
use super::models::Engagement;

/// (ai) The team's engagements, by name.
pub async fn list_for_team(team_id: Uuid) -> laravel::Result<Vec<EngagementDto>> {
    Ok(Engagement::query()
        .filter(Engagement::team_id.eq(team_id))
        .order_by(Engagement::name.asc())
        .get()
        .await?
        .into_iter()
        .map(dto)
        .collect())
}

/// (ai) One of the team's engagements; None when it's missing or another team's.
pub async fn in_team(team_id: Uuid, id: Uuid) -> laravel::Result<Option<EngagementDto>> {
    Ok(Engagement::query()
        .filter(Engagement::id.eq(id))
        .filter(Engagement::team_id.eq(team_id))
        .first()
        .await?
        .map(dto))
}

pub(super) fn dto(engagement: Engagement) -> EngagementDto {
    EngagementDto {
        id: engagement.id,
        name: engagement.name,
    }
}
