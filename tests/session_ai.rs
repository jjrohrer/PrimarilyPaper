//! (ai) The warning before an idle session ends (A11Y-40): pages learn the session's lifetime, and "Stay signed in"
//! renews it with a request only a signed-in person can make.

use app::domains::teams;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn stay_signed_in_answers_only_a_signed_in_person_with_the_lifetime(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    teams::ops::create_team(&mut user, "Mine", true).await?;
    let minutes = laravel::config().session.lifetime.as_secs() / 60;

    app.get("/session").await.assert_redirect();
    app.get("/session")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("minutes", minutes);
    app.get("/agreements")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("session_minutes", minutes);

    Ok(())
}
