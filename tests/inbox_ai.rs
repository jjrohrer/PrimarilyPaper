use app::domains::teams;
use app::domains::teams::mail::{AddedToTeamEmail, TeamInvitationEmail};
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;

const PASSWORD: &str = "correct-horse-battery-staple";

#[laravel::test]
async fn inviting_someone_with_an_account_emails_them_and_leaves_a_note(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Acme Legal", false).await?;
    let colleague = User::factory().create().await?;

    app.post(format!("/teams/{}/members", team.id))
        .acting_as(&owner)
        .form([("email", colleague.email.as_str()), ("role", "member")])
        .await
        .assert_redirect();

    let sent = mail.queued::<AddedToTeamEmail>();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].mailable().team, "Acme Legal");
    assert_eq!(sent[0].mailable().inviter, owner.name);

    let page = app.get("/inbox").acting_as(&colleague).await.assert_inertia();
    page.component("domains/inbox/Index")
        .equals("inbox_unread", 1)
        .equals("items.0.title", format!("{} added you to Acme Legal", owner.name))
        .equals("items.0.read", false);
    let item = page.prop("items.0.id").and_then(|id| id.as_str()).unwrap().to_string();

    app.put(format!("/inbox/{item}"))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.put(format!("/inbox/{item}"))
        .acting_as(&colleague)
        .await
        .assert_redirect_to(format!("/teams/{}", team.id));
    app.get("/inbox")
        .acting_as(&colleague)
        .await
        .assert_inertia()
        .equals("inbox_unread", 0)
        .equals("items.0.read", true);

    Ok(())
}

#[laravel::test]
async fn inviting_an_address_emails_it_and_the_note_comes_when_they_sign_up(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Acme Legal", false).await?;

    app.post(format!("/teams/{}/members", team.id))
        .acting_as(&owner)
        .form([("email", "newcomer@example.com"), ("role", "member")])
        .await
        .assert_redirect();
    let sent = mail.queued::<TeamInvitationEmail>();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].mailable().url.ends_with("/register"));

    app.post("/register")
        .form([
            ("name", "Newcomer"),
            ("email", "newcomer@example.com"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect();
    let newcomer = User::first_where(User::email.eq("newcomer@example.com"))
        .await?
        .unwrap();
    // (ai) Unconfirmed accounts can't open the inbox yet, so check what it will show once they confirm.
    let notes = app::domains::inbox::status::recent(&newcomer, 10).await?;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].title, format!("{} added you to Acme Legal", owner.name));

    Ok(())
}

#[laravel::test]
async fn marking_all_read_clears_the_count(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let colleague = User::factory().create().await?;
    for name in ["One", "Two"] {
        let mut owner = User::factory().create().await?;
        let team = teams::ops::create_team(&mut owner, name, false).await?;
        teams::ops::invite(team.id, &owner, &colleague.email, teams::TeamRole::Member).await?;
    }

    app.get("/inbox")
        .acting_as(&colleague)
        .await
        .assert_inertia()
        .equals("inbox_unread", 2);
    app.put("/inbox").acting_as(&colleague).await.assert_redirect();
    app.get("/inbox")
        .acting_as(&colleague)
        .await
        .assert_inertia()
        .equals("inbox_unread", 0);

    Ok(())
}

#[laravel::test]
async fn a_note_can_be_marked_unread_archived_and_restored(app: Application) -> laravel::Result<()> {
    use app::domains::inbox::{InboxTone, NewInboxItemDto, ops, status};

    let me = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    ops::deliver(
        me.id,
        NewInboxItemDto {
            tone: InboxTone::Info,
            title: "Review finished".into(),
            body: None,
            link: None,
        },
    )
    .await?;
    let item = status::recent(&me, 10).await?.remove(0).id;
    let unread = async |user: &User| status::unread_count(user).await.unwrap();

    app.put(format!("/inbox/{item}")).acting_as(&me).await.assert_redirect();
    assert_eq!(unread(&me).await, 0);
    app.delete(format!("/inbox/{item}/read"))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.delete(format!("/inbox/{item}/read"))
        .acting_as(&me)
        .await
        .assert_redirect();
    assert_eq!(unread(&me).await, 1);

    app.post(format!("/inbox/{item}/archive"))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.post(format!("/inbox/{item}/archive"))
        .acting_as(&me)
        .await
        .assert_redirect()
        .assert_session_has("status", "Archived: Review finished.");
    assert_eq!(unread(&me).await, 0);
    assert!(status::recent(&me, 10).await?.is_empty());
    app.get("/inbox?view=archived")
        .acting_as(&me)
        .await
        .assert_inertia()
        .equals("view", "archived")
        .equals("items.0.title", "Review finished")
        .equals("items.0.read", true);

    app.delete(format!("/inbox/{item}/archive"))
        .acting_as(&me)
        .await
        .assert_redirect();
    assert_eq!(status::recent(&me, 10).await?.len(), 1);

    Ok(())
}
