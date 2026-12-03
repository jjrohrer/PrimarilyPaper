//! (ai) The two OAuth endpoints an MCP client calls directly (no browser, no session): registering itself, and
//! swapping a code or refresh token for tokens. Errors use OAuth's JSON shape rather than Laravel's.

use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use super::{OAuthError, oauth};

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[serde(default)]
    client_name: String,
    #[serde(default)]
    redirect_uris: Vec<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct TokenRequest {
    #[serde(default)]
    grant_type: String,
    #[serde(default)]
    client_id: String,
    #[serde(default)]
    code: String,
    #[serde(default)]
    redirect_uri: String,
    #[serde(default)]
    code_verifier: String,
    #[serde(default)]
    refresh_token: String,
}

/// (ai) `POST /api/oauth/register` (RFC 7591). Every client is public: it proves itself with PKCE, not a secret.
pub async fn register(Valid(form): Valid<Registration>) -> laravel::Result<Response> {
    Ok(
        match oauth::register_client(&form.client_name, &form.redirect_uris).await? {
            Ok(client) => (
                StatusCode::CREATED,
                Json(json!({
                    "client_id": client.id,
                    "client_name": client.name,
                    "redirect_uris": client.redirect_uris,
                    "grant_types": ["authorization_code", "refresh_token"],
                    "response_types": ["code"],
                    "token_endpoint_auth_method": "none",
                })),
            )
                .into_response(),
            Err(error) => refuse(&error),
        },
    )
}

/// (ai) `POST /api/oauth/token`: `authorization_code` (with the PKCE verifier) or `refresh_token`.
pub async fn token(Valid(form): Valid<TokenRequest>) -> laravel::Result<Response> {
    let Ok(client_id) = form.client_id.parse::<Uuid>() else {
        return Ok(refuse(&OAuthError::InvalidClient));
    };
    let outcome = match form.grant_type.as_str() {
        "authorization_code" if form.code.is_empty() || form.code_verifier.is_empty() => Err(
            OAuthError::InvalidRequest("code and code_verifier are required.".to_string()),
        ),
        "authorization_code" => {
            oauth::exchange_code(client_id, &form.code, &form.redirect_uri, &form.code_verifier).await?
        }
        "refresh_token" if form.refresh_token.is_empty() => {
            Err(OAuthError::InvalidRequest("refresh_token is required.".to_string()))
        }
        "refresh_token" => oauth::refresh(client_id, &form.refresh_token).await?,
        _ => Err(OAuthError::UnsupportedGrantType),
    };

    Ok(match outcome {
        Ok(grant) => ([("cache-control", "no-store")], Json(grant)).into_response(),
        Err(error) => refuse(&error),
    })
}

fn refuse(error: &OAuthError) -> Response {
    let status = match error {
        OAuthError::InvalidClient => StatusCode::UNAUTHORIZED,
        _ => StatusCode::BAD_REQUEST,
    };
    (
        status,
        [("cache-control", "no-store")],
        Json(json!({ "error": error.code(), "error_description": error.to_string() })),
    )
        .into_response()
}
