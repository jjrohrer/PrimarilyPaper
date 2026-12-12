use laravel::testing::prelude::*;

// (ai) The logo JJ approved on 2026-12-12: the tab icon, the phone home-screen icon and the manifest that names them.

#[laravel::test]
async fn every_page_links_the_tab_and_home_screen_icons(app: Application) {
    let page = app.get("/").await;
    page.assert_ok()
        .assert_see_html(r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#)
        .assert_see_html(r#"<link rel="apple-touch-icon" href="/apple-touch-icon.png">"#)
        .assert_see_html(r#"<link rel="manifest" href="/site.webmanifest">"#);
}

#[laravel::test]
async fn the_web_manifest_takes_its_name_from_the_configured_product_name(app: Application) {
    let manifest = app.get("/site.webmanifest").await;
    manifest.assert_ok().assert_json(serde_json::json!({
        "name": app::config::product_name(),
        "icons": [{ "src": "/icon-192.png" }, { "src": "/icon-512.png" }],
    }));
}

#[test]
fn the_icon_files_are_in_public() {
    for file in [
        "favicon.ico",
        "favicon.svg",
        "apple-touch-icon.png",
        "icon-192.png",
        "icon-512.png",
        "mark.svg",
        "mark-on-dark.svg",
    ] {
        assert!(
            std::path::Path::new("public").join(file).is_file(),
            "public/{file} is missing"
        );
    }
}
