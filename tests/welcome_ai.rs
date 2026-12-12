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
