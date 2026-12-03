//! (ai) How an MCP client finds browser sign-in. A request to `/api/mcp` without a valid token gets `401` with
//! `WWW-Authenticate: Bearer resource_metadata="…"` (RFC 9728); that document names this app as the authorization
//! server, whose metadata (RFC 8414) lists the authorize, token and registration endpoints.

use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::{Value, json};

fn base() -> String {
    laravel::config().app.url.trim_end_matches('/').to_string()
}

fn resource_metadata_url() -> String {
    format!("{}/.well-known/oauth-protected-resource/api/mcp", base())
}

/// (ai) `/.well-known/oauth-protected-resource` (and the same under `/api/mcp`, where clients look first).
pub async fn protected_resource() -> Json<Value> {
    Json(json!({
        "resource": format!("{}/api/mcp", base()),
        "authorization_servers": [base()],
        "bearer_methods_supported": ["header"],
        "scopes_supported": ["mcp"],
        "resource_name": laravel::config().app.name.clone(),
    }))
}

/// (ai) `/.well-known/oauth-authorization-server`.
pub async fn authorization_server() -> Json<Value> {
    let base = base();
    Json(json!({
        "issuer": base,
        "authorization_endpoint": format!("{base}/oauth/authorize"),
        "token_endpoint": format!("{base}/api/oauth/token"),
        "registration_endpoint": format!("{base}/api/oauth/register"),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "scopes_supported": ["mcp"],
    }))
}

/// (ai) Adds the sign-in hint to a 401 from the token guard, so a client without a token knows where to get one.
#[middleware]
pub async fn bearer_challenge(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    if response.status() == StatusCode::UNAUTHORIZED
        && let Ok(value) = format!("Bearer resource_metadata=\"{}\"", resource_metadata_url()).parse()
    {
        response.headers_mut().insert("www-authenticate", value);
    }
    response
}
