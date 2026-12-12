use laravel::model::{create, update};
use laravel::str::{self, Uuid};
use laravel::time::Dates;

use super::IssuedTokenDto;
use super::models::ApiToken;
use crate::domains::hashing;
use crate::models::User;

/// (ai) Issues a token for the user in one team. The plain token is returned once and never stored.
pub async fn issue_token(user: &User, team_id: Uuid, name: &str) -> laravel::Result<IssuedTokenDto> {
    let plain_token = str::random(48);

    create!(ApiToken {
        user_id: user.id,
        team_id,
        name,
        token_hash: hashing::sha256(&plain_token),
    })
    .await?;

    let endpoint = format!("{}/api/mcp", laravel::config().app.url.trim_end_matches('/'));
    let connect_command = format!(
        "claude mcp add --transport http principallypaper {endpoint} --header \"Authorization: Bearer {plain_token}\""
    );

    Ok(IssuedTokenDto {
        plain_token,
        connect_command,
    })
}

pub async fn revoke(user: &User, token_id: Uuid) -> laravel::Result<()> {
    ApiToken::query()
        .filter(ApiToken::id.eq(token_id))
        .filter(ApiToken::user_id.eq(user.id))
        .delete()
        .await?;

    Ok(())
}

/// (ai) Finds the user a plain token belongs to and records that it was used. Disabled users get nothing.
pub(super) async fn authenticate(plain_token: &str) -> laravel::Result<Option<User>> {
    let Some(mut token) = ApiToken::first_where(ApiToken::token_hash.eq(hashing::sha256(plain_token))).await? else {
        return Ok(None);
    };
    let Some(user) = User::find(token.user_id).await? else {
        return Ok(None);
    };
    if user.disabled_at.is_some() || token.expires_at.is_some_and(|at| at.is_past()) {
        return Ok(None);
    }
    update!(token {
        last_used_at: laravel::now()
    })
    .await?;

    Ok(Some(user))
}
