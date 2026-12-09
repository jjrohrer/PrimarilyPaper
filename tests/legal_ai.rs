use laravel::testing::prelude::*;

// (ai) The footer links to these; they must open for anyone, signed in or not.
#[laravel::test]
async fn the_legal_pages_open_without_an_account(app: Application) {
    for (path, component) in [
        ("/terms", "domains/legal/Terms"),
        ("/privacy", "domains/legal/Privacy"),
        ("/contact", "domains/legal/Contact"),
    ] {
        app.get(path).await.assert_ok().assert_inertia().component(component);
    }
}
