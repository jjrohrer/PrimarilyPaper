use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use super::ApiTokenDto;

#[model]
pub(super) struct ApiToken {
    pub id: Uuid,
    pub user_id: i64,
    pub team_id: Uuid,
    pub name: String,
    pub token_hash: String,
    pub last_used_at: Option<Timestamp>,
    /// (ai) Set for tokens issued through browser sign-in (they last an hour and are renewed); personal tokens don't expire.
    pub expires_at: Option<Timestamp>,
    pub oauth_client_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ApiToken {
    pub(super) fn into_dto(self) -> ApiTokenDto {
        ApiTokenDto {
            id: self.id,
            name: self.name,
            team_id: self.team_id,
            last_used_at: self.last_used_at,
            browser: self.oauth_client_id.is_some(),
            created_at: self.created_at,
        }
    }
}

/// (ai) An MCP client that registered itself for browser sign-in. `redirect_uris` holds one address per line.
#[model(table = "oauth_clients")]
pub(super) struct OAuthClient {
    pub id: Uuid,
    pub name: String,
    pub redirect_uris: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl OAuthClient {
    pub(super) fn allows(&self, redirect_uri: &str) -> bool {
        self.redirect_uris.lines().any(|allowed| allowed == redirect_uri)
    }
}

/// (ai) A single-use authorization code, from approving a client in the browser until the client swaps it.
#[model(table = "oauth_codes")]
pub(super) struct OAuthCode {
    pub id: Uuid,
    pub code_hash: String,
    pub oauth_client_id: Uuid,
    pub user_id: i64,
    pub team_id: Uuid,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// (ai) Renews the access token it belongs to; replaced by a new one each time it is used.
#[model(table = "oauth_refresh_tokens")]
pub(super) struct OAuthRefreshToken {
    pub id: Uuid,
    pub token_hash: String,
    pub api_token_id: Uuid,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
