use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::domains::access::{self, ApiTokens, oauth_api};
use crate::domains::mcp;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // (ai) Throttle after the token guard, so the limit is per user rather than per IP address. 120 calls a minute is
    // far more than an AI reviewing an agreement needs, and stops a runaway client from flooding the server.
    // (ai) Browser sign-in for MCP clients: registering, and swapping codes or refresh tokens (per IP address).
    route
        .post("/oauth/register", oauth_api::register)
        .middleware(Throttle::per_hour(30).bucket("oauth-register"));
    route
        .post("/oauth/token", oauth_api::token)
        .middleware(Throttle::per_minute(30).bucket("oauth-token"));

    route
        .middleware(access::bearer_challenge)
        .middleware(Authenticate::via::<ApiTokens>())
        .middleware(RequireVerifiedEmail)
        .middleware(Throttle::per_minute(120).bucket("mcp"))
        .group(|route| {
            route.post("/mcp", mcp::handler::store);
        });
    route.get("/mcp", async || StatusCode::METHOD_NOT_ALLOWED);
}
