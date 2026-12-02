use laravel::str::Uuid;

use super::ReviewDto;
use super::models::Review;

pub async fn for_version(version_id: Uuid) -> laravel::Result<Vec<ReviewDto>> {
    let reviews = Review::query()
        .filter(Review::version_id.eq(version_id))
        .order_by(Review::created_at.asc())
        .get()
        .await?;

    Ok(reviews.into_iter().map(Review::into_dto).collect())
}
