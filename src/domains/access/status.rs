use laravel::str::Uuid;

use super::ApiTokenDto;
use super::models::ApiToken;
use crate::domains::hashing;
use crate::models::User;

pub async fn tokens_of(user: &User) -> laravel::Result<Vec<ApiTokenDto>> {
    let tokens = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .order_by(ApiToken::created_at.desc())
        .get()
        .await?;

    Ok(tokens.into_iter().map(ApiToken::into_dto).collect())
}

/// (ai) The team a plain bearer token acts for.
pub async fn team_of_token(plain_token: &str) -> laravel::Result<Option<Uuid>> {
    Ok(
        ApiToken::first_where(ApiToken::token_hash.eq(hashing::sha256(plain_token)))
            .await?
            .map(|token| token.team_id),
    )
}
