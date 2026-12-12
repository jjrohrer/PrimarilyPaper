use laravel::prelude::*;
use serde_json::{Value, json};

/// (ai) `/site.webmanifest`, served rather than a static file so the home-screen name comes from `APP_NAME`.
pub async fn show() -> Json<Value> {
    let name = crate::config::product_name();
    Json(json!({
        "name": name,
        "short_name": name,
        "start_url": "/",
        "display": "browser",
        "background_color": "#f7f5f0",
        "theme_color": "#1e3c70",
        "icons": [
            { "src": "/icon-192.png", "sizes": "192x192", "type": "image/png" },
            { "src": "/icon-512.png", "sizes": "512x512", "type": "image/png" },
        ],
    }))
}
