//! (ai) Browser sign-in for MCP clients: OAuth 2.1 authorization code with PKCE, as the MCP specification asks.
//! A client registers itself (dynamic registration, public client, no secret), a signed-in person approves it for
//! one of their teams, and the client swaps the single-use code for an access token and a refresh token.
//! The access token is an ordinary API token that expires after an hour, so the MCP guard is unchanged; each
//! refresh replaces both tokens. Revoking the access token on the profile page ends the connection.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::{self, Uuid};
use sha2::{Digest, Sha256};

use super::models::{ApiToken, OAuthClient, OAuthCode, OAuthRefreshToken};
use super::{OAuthClientDto, OAuthError, TokenGrantDto};
use crate::domains::{hashing, teams};
use crate::models::User;

const ACCESS_LIFETIME_MINUTES: i64 = 60;
const REFRESH_LIFETIME_DAYS: i64 = 30;
const CODE_LIFETIME_MINUTES: i64 = 5;

/// (ai) Dynamic client registration. Redirect addresses must be HTTPS, or HTTP on this machine (where Claude Code
/// listens for the browser to come back).
pub async fn register_client(
    name: &str,
    redirect_uris: &[String],
) -> laravel::Result<Result<OAuthClientDto, OAuthError>> {
    if redirect_uris.is_empty() || redirect_uris.len() > 10 {
        return Ok(Err(OAuthError::InvalidRedirectUri(
            "Give between one and ten redirect_uris.".to_string(),
        )));
    }
    if let Some(bad) = redirect_uris.iter().find(|uri| !acceptable_redirect(uri)) {
        return Ok(Err(OAuthError::InvalidRedirectUri(format!(
            "{bad} must use https, or http on localhost."
        ))));
    }
    let name = name.trim();
    let name = if name.is_empty() { "MCP client" } else { name };
    let client = create!(OAuthClient {
        name: name.chars().take(100).collect::<String>(),
        redirect_uris: redirect_uris.join("\n"),
    })
    .await?;

    Ok(Ok(client_dto(client)))
}

/// (ai) The client and redirect address of an authorization request, if they belong together. Anything else must
/// not be redirected to, so the caller shows an error page instead.
pub async fn requested_client(client_id: Uuid, redirect_uri: &str) -> laravel::Result<Option<OAuthClientDto>> {
    Ok(OAuthClient::find(client_id)
        .await?
        .filter(|client| client.allows(redirect_uri))
        .map(client_dto))
}

/// (ai) Records an approval and returns the single-use code to send back to the client.
pub async fn approve(
    user: &User,
    team_id: Uuid,
    client_id: Uuid,
    redirect_uri: &str,
    code_challenge: &str,
) -> laravel::Result<Option<String>> {
    if requested_client(client_id, redirect_uri).await?.is_none()
        || teams::status::role_in(user, team_id).await?.is_none()
    {
        return Ok(None);
    }
    let code = str::random(48);
    create!(OAuthCode {
        code_hash: hashing::sha256(&code),
        oauth_client_id: client_id,
        user_id: user.id,
        team_id,
        redirect_uri,
        code_challenge,
        expires_at: laravel::now().plus(CODE_LIFETIME_MINUTES.minutes()),
    })
    .await?;

    Ok(Some(code))
}

/// (ai) Swaps a code for tokens. The code is used up whatever happens, so a stolen code can't be tried twice.
pub async fn exchange_code(
    client_id: Uuid,
    code: &str,
    redirect_uri: &str,
    code_verifier: &str,
) -> laravel::Result<Result<TokenGrantDto, OAuthError>> {
    let Some(stored) = OAuthCode::first_where(OAuthCode::code_hash.eq(hashing::sha256(code))).await? else {
        return Ok(Err(OAuthError::InvalidGrant));
    };
    OAuthCode::query().filter(OAuthCode::id.eq(stored.id)).delete().await?;

    if stored.expires_at.is_past()
        || stored.oauth_client_id != client_id
        || stored.redirect_uri != redirect_uri
        || challenge_of(code_verifier) != stored.code_challenge
    {
        return Ok(Err(OAuthError::InvalidGrant));
    }
    let Some(client) = OAuthClient::find(client_id).await? else {
        return Ok(Err(OAuthError::InvalidClient));
    };

    Ok(Ok(grant(&client, stored.user_id, stored.team_id).await?))
}

/// (ai) Renews a connection: the old access and refresh tokens are replaced by new ones.
pub async fn refresh(client_id: Uuid, refresh_token: &str) -> laravel::Result<Result<TokenGrantDto, OAuthError>> {
    let Some(stored) =
        OAuthRefreshToken::first_where(OAuthRefreshToken::token_hash.eq(hashing::sha256(refresh_token))).await?
    else {
        return Ok(Err(OAuthError::InvalidGrant));
    };
    let Some(access) = ApiToken::find(stored.api_token_id).await? else {
        return Ok(Err(OAuthError::InvalidGrant));
    };
    if stored.expires_at.is_past() || access.oauth_client_id != Some(client_id) {
        return Ok(Err(OAuthError::InvalidGrant));
    }
    let Some(client) = OAuthClient::find(client_id).await? else {
        return Ok(Err(OAuthError::InvalidClient));
    };
    // (ai) Deleting the access token also deletes this refresh token (cascade), so neither can be used again.
    ApiToken::query().filter(ApiToken::id.eq(access.id)).delete().await?;

    Ok(Ok(grant(&client, access.user_id, access.team_id).await?))
}

async fn grant(client: &OAuthClient, user_id: i64, team_id: Uuid) -> laravel::Result<TokenGrantDto> {
    let access_token = str::random(48);
    let refresh_token = str::random(48);
    let access = create!(ApiToken {
        user_id,
        team_id,
        name: &client.name,
        token_hash: hashing::sha256(&access_token),
        expires_at: laravel::now().plus(ACCESS_LIFETIME_MINUTES.minutes()),
        oauth_client_id: client.id,
    })
    .await?;
    create!(OAuthRefreshToken {
        token_hash: hashing::sha256(&refresh_token),
        api_token_id: access.id,
        expires_at: laravel::now().plus(REFRESH_LIFETIME_DAYS.days()),
    })
    .await?;

    Ok(TokenGrantDto {
        access_token,
        token_type: "Bearer".to_string(),
        expires_in: ACCESS_LIFETIME_MINUTES * 60,
        refresh_token,
        scope: "mcp".to_string(),
    })
}

/// (ai) PKCE S256: the challenge is the base64url SHA-256 of the verifier, without padding.
pub(super) fn challenge_of(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn acceptable_redirect(uri: &str) -> bool {
    let Some((scheme, rest)) = uri.split_once("://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit_once(':').map_or(host, |(name, port)| {
        if port.chars().all(|c| c.is_ascii_digit()) && !name.ends_with(':') {
            name
        } else {
            host
        }
    });
    match scheme {
        "https" => !host.is_empty(),
        "http" => matches!(host, "localhost" | "127.0.0.1" | "[::1]"),
        _ => false,
    }
}

fn client_dto(client: OAuthClient) -> OAuthClientDto {
    OAuthClientDto {
        id: client.id,
        name: client.name,
        redirect_uris: client.redirect_uris.lines().map(str::to_string).collect(),
    }
}
