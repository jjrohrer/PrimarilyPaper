use app::models::User;
use laravel::testing::prelude::*;

// (ai) The landing page promises the visitor can check the hash with `shasum`; this is the value
// `printf '%s\n' "<clause>" | shasum -a 256` printed for the sample clause on 2026-12-02.
const SHASUM_OF_SAMPLE_CLAUSE: &str = "cba5f674c4dcc45a914499c8c5837a4939987cc8c9dbf5c064f748b0b4f4e89f";
// (ai) The same clause with one letter dropped ("confidental"), shown beside it: `shasum` gives this instead.
const SHASUM_OF_ALTERED_CLAUSE: &str = "56cd32db157b61cf5bb1f779b0394ca49139cc4e7487a491ccb753a056635fa1";

#[laravel::test]
async fn the_landing_page_shows_a_hash_that_shasum_reproduces(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("fingerprint.hash", SHASUM_OF_SAMPLE_CLAUSE)
        .equals("altered_fingerprint.hash", SHASUM_OF_ALTERED_CLAUSE);
}

#[laravel::test]
async fn signed_in_people_still_reach_the_landing_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");

    Ok(())
}

// (ai) The home page links each moment to its standard form by slug; a renamed or removed form would leave a link that
// quietly falls back to the agreements list.
#[test]
fn every_form_the_home_page_links_to_exists() {
    let root = env!("CARGO_MANIFEST_DIR");
    let page = std::fs::read_to_string(format!("{root}/resources/js/pages/Welcome.tsx")).unwrap();
    let slugs: Vec<&str> = page
        .split('\'')
        .filter(|piece| piece.starts_with("common-paper-") && !piece.contains(' '))
        .collect();
    assert!(slugs.len() >= 12, "expected the moments' forms, found {slugs:?}");
    for slug in slugs {
        assert!(
            std::path::Path::new(&format!("{root}/database/templates/{slug}.json")).exists(),
            "the home page links to `{slug}`, which is not in database/templates"
        );
    }
}
