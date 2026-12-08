use app::domains::{access, teams};
use app::models::User;
use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::mail;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;

const PASSWORD: &str = "correct-horse-battery-staple";

#[laravel::test]
async fn new_accounts_confirm_their_email_before_using_the_app(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Newcomer"),
            ("email", "newcomer@example.com"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect_to("/verify-email");
    let user = User::first_where(User::email.eq("newcomer@example.com"))
        .await?
        .unwrap();
    assert!(!user.has_verified_email());

    app.get("/agreements")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");
    app.get("/profile").acting_as(&user).await.assert_ok();
    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("domains/users/VerifyEmail")
        .equals("email", "newcomer@example.com");

    app.post("/verify-email").acting_as(&user).await.assert_redirect();
    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 2, "one at sign-up, one resent");

    app.get(&emails[1].mailable().url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/agreements");
    let confirmed = User::find(user.id).await?.unwrap();
    assert!(confirmed.has_verified_email());
    app.get("/agreements").acting_as(&confirmed).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn changing_your_email_asks_you_to_confirm_it_again(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", "moved@example.com")])
        .await
        .assert_redirect();

    let moved = User::find(user.id).await?.unwrap();
    assert_eq!(moved.email, "moved@example.com");
    assert!(!moved.has_verified_email());
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);
    app.get("/agreements")
        .acting_as(&moved)
        .await
        .assert_redirect_to("/verify-email");

    // (ai) Saving the profile without changing the email keeps it confirmed and sends nothing.
    let other = User::factory().create().await?;
    app.put("/profile")
        .acting_as(&other)
        .form([("name", "Renamed"), ("email", other.email.as_str())])
        .await
        .assert_redirect();
    assert!(User::find(other.id).await?.unwrap().has_verified_email());
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn mcp_needs_a_confirmed_email_and_is_rate_limited(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Team", true).await?;
    let token = access::ops::issue_token(&user, team.id, "test").await?.plain_token;
    let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    // (ai) The limit refills continuously (one call every half second), so a slow machine would earn an extra call
    // while making the first 120. Stopping the clock makes the count exact.
    app.freeze_time();

    for _ in 0..120 {
        app.post("/api/mcp").token(&token).json(list.clone()).await.assert_ok();
    }
    app.post("/api/mcp")
        .token(&token)
        .json(list.clone())
        .await
        .assert_status(429)
        .assert_error::<TooManyAttempts>();
    app.travel(1.minutes());
    app.post("/api/mcp").token(&token).json(list.clone()).await.assert_ok();

    let mut unconfirmed = User::factory().unverified().create().await?;
    let theirs = teams::ops::create_team(&mut unconfirmed, "Theirs", true).await?;
    let token = access::ops::issue_token(&unconfirmed, theirs.id, "test")
        .await?
        .plain_token;
    app.post("/api/mcp").token(&token).json(list).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn reset_emails_are_rate_limited_with_a_note_saying_how_long_to_wait(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    let form = [("email", user.email.as_str())];
    app.freeze_time();

    for _ in 0..3 {
        app.post("/forgot-password")
            .from("/forgot-password")
            .form(form)
            .await
            .assert_redirect_back();
    }
    let limited = app.post("/forgot-password").from("/forgot-password").form(form).await;
    limited.assert_redirect_back();
    let note = limited
        .session("warning")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_string();
    assert!(note.starts_with("Too many attempts. Please wait"), "{note}");

    // (ai) Another address (IP) has its own allowance.
    app.post("/forgot-password")
        .from("/forgot-password")
        .with_ip([203, 0, 113, 7])
        .form(form)
        .await
        .assert_redirect_back();

    Ok(())
}

#[laravel::test]
async fn outside_production_a_test_account_can_skip_the_emailed_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    app.post("/register")
        .form([
            ("name", "Tester"),
            ("email", "tester@example.com"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect_to("/verify-email");
    let user = User::first_where(User::email.eq("tester@example.com")).await?.unwrap();

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("bypass", "testing");
    app.post("/verify-email/bypass")
        .acting_as(&user)
        .await
        .assert_redirect_to("/agreements");
    assert!(User::find(user.id).await?.unwrap().has_verified_email());
    assert_eq!(
        mail.queued::<VerificationEmail>().len(),
        1,
        "only the one sent at sign-up"
    );
    app.post("/verify-email/bypass").await.assert_redirect_to("/login");

    Ok(())
}

#[test]
fn the_bypass_is_off_in_production_only() {
    use app::domains::users::verification_pages::bypass_for;
    assert_eq!(bypass_for("production"), None);
    assert_eq!(bypass_for("preview").as_deref(), Some("preview"));
    assert_eq!(bypass_for("local").as_deref(), Some("local"));
}
