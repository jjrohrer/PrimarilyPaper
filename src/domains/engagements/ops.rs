use laravel::model::create;
use laravel::str::Uuid;

use super::models::Engagement;
use super::{Choice, EngagementDto, status};

pub async fn create(team_id: Uuid, name: &str) -> laravel::Result<EngagementDto> {
    let engagement = create!(Engagement {
        team_id,
        name: name.trim(),
    })
    .await?;

    Ok(status::dto(engagement))
}

/// (ai) None when the engagement is missing or another team's.
pub async fn rename(team_id: Uuid, id: Uuid, name: &str) -> laravel::Result<Option<EngagementDto>> {
    let changed = Engagement::query()
        .filter(Engagement::id.eq(id))
        .filter(Engagement::team_id.eq(team_id))
        .update()
        .name(name.trim())
        .await?;
    if changed == 0 {
        return Ok(None);
    }

    status::in_team(team_id, id).await
}

/// (ai) The engagement a form chose, creating a new one if asked. Err when the chosen one isn't the team's.
pub async fn resolve(team_id: Uuid, choice: Choice) -> laravel::Result<Result<Option<Uuid>, ()>> {
    Ok(match choice {
        Choice::None => Ok(None),
        Choice::Existing(id) => match status::in_team(team_id, id).await? {
            Some(engagement) => Ok(Some(engagement.id)),
            None => Err(()),
        },
        Choice::New(name) => Ok(Some(create(team_id, &name).await?.id)),
    })
}
