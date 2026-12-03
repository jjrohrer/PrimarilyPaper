use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::domains::access::ApiTokens;
use crate::domains::mcp;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // (ai) Throttle after the token guard, so the limit is per user rather than per IP address. 120 calls a minute is
    // far more than an AI reviewing an agreement needs, and stops a runaway client from flooding the server.
    route
        .middleware(Authenticate::via::<ApiTokens>())
        .middleware(RequireVerifiedEmail)
        .middleware(Throttle::per_minute(120).bucket("mcp"))
        .group(|route| {
            route.post("/mcp", mcp::handler::store);
        });
    route.get("/mcp", async || StatusCode::METHOD_NOT_ALLOWED);
}
