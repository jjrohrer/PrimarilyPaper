use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::domains::access::ApiTokens;
use crate::domains::mcp;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.post("/mcp", mcp::handler::store);
    });
    route.get("/mcp", async || StatusCode::METHOD_NOT_ALLOWED);
}
