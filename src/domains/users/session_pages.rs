//! (ai) `GET /session`: "Stay signed in". Any signed-in request renews the session's idle lifetime, so this answers
//! with how many minutes the session now has, for the warning shown before it ends (A11Y-40, WCAG 2.2.1).

use laravel::prelude::*;
use serde_json::json;

pub async fn show() -> Json<serde_json::Value> {
    Json(json!({ "minutes": session_minutes() }))
}

/// (ai) How long an idle session lasts, in whole minutes, as the page's timer counts it.
pub fn session_minutes() -> u64 {
    laravel::config().session.lifetime.as_secs() / 60
}
