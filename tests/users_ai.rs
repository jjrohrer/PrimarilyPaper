use app::domains::{access, teams};
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

const PASSWORD: &str = "correct-horse-battery-staple";

#[laravel::test]
async fn signing_up_creates_a_personal_team_and_joins_waiting_invitations(app: Application) -> laravel::Result<()> {
    let mut inviter = User::factory().create().await?;
    let shared = teams::ops::create_team(&mut inviter, "Shared", false).await?;
    teams::ops::invite(shared.id, &inviter, "Newcomer@Example.com", teams::TeamRole::Member).await?;

    app.post("/register")
        .form([
            ("name", "Newcomer"),
            ("email", "Newcomer@Example.com"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect_to("/verify-email");

    let user = User::first_where(User::email.eq("newcomer@example.com"))
        .await?
        .unwrap();
    let names: Vec<String> = teams::status::teams_of(&user)
        .await?
        .into_iter()
        .map(|team| team.name)
        .collect();

    assert_eq!(names, ["Newcomer's team", "Shared"]);
    app.assert_database_count("team_invitations", 0).await;

    Ok(())
}

#[laravel::test]
async fn people_sign_in_with_their_password_unless_disabled(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: PASSWORD }).await?;
    let disabled = create!(User::factory() { password: PASSWORD, disabled_at: laravel::now() }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post("/login")
        .from("/login")
        .form([("email", disabled.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/agreements")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn people_can_reset_a_forgotten_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();
    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn people_manage_their_profile_and_mcp_tokens(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "Renamed"), ("email", user.email.as_str())])
        .await
        .assert_redirect();
    app.assert_database_has("users", json!({ "id": user.id, "name": "Renamed" }))
        .await;

    app.post("/profile/tokens")
        .acting_as(&user)
        .form([("name", "Laptop")])
        .await
        .assert_redirect();
    let tokens = access::status::tokens_of(&user).await?;
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].team_id, team.id);

    app.delete(format!("/profile/tokens/{}", tokens[0].id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.assert_database_count("api_tokens", 0).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_disable_others_but_not_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.get("/admin/users").acting_as(&member).await.assert_forbidden();
    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("domains/users/AdminIndex")
        .has_count("accounts", 2);

    app.put(format!("/admin/users/{}", member.id))
        .acting_as(&admin)
        .json(json!({ "disabled": true }))
        .await
        .assert_redirect();
    assert!(User::find_or_fail(member.id).await?.disabled_at.is_some());

    app.put(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .json(json!({ "disabled": true }))
        .await
        .assert_redirect();
    assert!(User::find_or_fail(admin.id).await?.disabled_at.is_none());

    Ok(())
}

#[laravel::test]
async fn a_form_left_open_until_its_session_expired_says_so(app: Application) -> laravel::Result<()> {
    // (ai) No CSRF token and no same-origin header: what an expired session looks like. An Inertia visit goes back
    // with a note instead of a bare 419.
    app.post("/login")
        .header("X-Inertia", "true")
        .header("Sec-Fetch-Site", "cross-site")
        .from("/login")
        .form([("email", "someone@example.com"), ("password", PASSWORD)])
        .await
        .assert_status(303)
        .assert_session_has(
            "warning",
            "This page had expired, so nothing was sent. Please try again.",
        );

    Ok(())
}
