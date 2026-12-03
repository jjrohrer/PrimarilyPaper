//! (ai) Access: who is calling, and for which team. Personal API tokens are stored only as SHA-256 and each
//! acts for one user in one team; an MCP client sends one as a bearer token. People create and revoke them
//! on their profile page. Browser-based OAuth for MCP comes later and replaces the copy-paste step.

mod console;
mod discovery;
mod guard;
mod models;
pub mod oauth;
pub mod oauth_api;
pub mod oauth_pages;
pub mod ops;
pub mod status;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

pub use discovery::{authorization_server, bearer_challenge, protected_resource};
pub use guard::ApiTokens;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApiTokenDto {
    pub id: Uuid,
    pub name: String,
    pub team_id: Uuid,
    pub last_used_at: Option<Timestamp>,
    /// (ai) True for a connection made by signing in through the browser (it renews itself).
    pub browser: bool,
    pub created_at: Timestamp,
}

/// (ai) A token as it is shown exactly once, right after it is issued.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssuedTokenDto {
    pub plain_token: String,
    pub connect_command: String,
}

/// (ai) A registered MCP client, as shown on the approval page.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OAuthClientDto {
    pub id: Uuid,
    pub name: String,
    pub redirect_uris: Vec<String>,
}

/// (ai) The token response of OAuth 2.1 (RFC 6749 §5.1).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TokenGrantDto {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub refresh_token: String,
    pub scope: String,
}

/// (ai) OAuth error responses (RFC 6749 §5.2, RFC 7591 §3.2.2), sent as `{ "error": code, "error_description" }`.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum OAuthError {
    #[error("{0}")]
    InvalidRequest(String),
    #[error("Unknown client.")]
    InvalidClient,
    #[error("The code or refresh token is invalid, expired, used, or for another client.")]
    InvalidGrant,
    #[error("Only authorization_code and refresh_token are supported.")]
    UnsupportedGrantType,
    #[error("{0}")]
    InvalidRedirectUri(String),
}

impl OAuthError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidRequest(_) => "invalid_request",
            Self::InvalidClient => "invalid_client",
            Self::InvalidGrant => "invalid_grant",
            Self::UnsupportedGrantType => "unsupported_grant_type",
            Self::InvalidRedirectUri(_) => "invalid_redirect_uri",
        }
    }
}
