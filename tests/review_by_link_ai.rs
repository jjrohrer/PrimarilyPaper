//! (ai) Inviting a reviewer by link: the sender copies the link and shares it themselves, so no email address is
//! needed and nothing is ever emailed, and the link keeps working through updates until it's withdrawn.

use app::domains::counterparty::mail::{
    ReviewInvitationEmail, ReviewReminderEmail, ReviewUpdateEmail, ReviewWithdrawnEmail,
};
use app::domains::documents::blocks::{Block, Span};
use app::domains::{counterparty, documents, teams};
use app::models::User;
use laravel::mail;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

/// (ai) Fills in Party 1 with `party` and publishes the result as the next minor version.
async fn edit_and_publish(app: &Application, user: &User, team: Uuid, id: Uuid, party: &str) -> laravel::Result<()> {
    let view = documents::status::current_in_team(team, id).await?.unwrap();
    let mut tree: Vec<Block> = documents::status::blocks_at(view.version_id).await?.unwrap();
    tree.iter_mut()
        .find(|block| block.id == "cover-party-1")
        .unwrap()
        .content = vec![Span::Text { text: party.into() }];
    app.post(format!("/agreements/{id}/drafts"))
        .acting_as(user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(&tree).unwrap(),
            "summary": "Filled in the Cover Page",
        }))
        .await
        .assert_redirect();
    app.post(format!("/agreements/{id}/versions"))
        .acting_as(user)
        .form([("bump", "minor")])
        .await
        .assert_redirect();
    Ok(())
}

async fn start_and_publish(app: &Application) -> laravel::Result<(User, Uuid)> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Vendor", true).await?;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Acme NDA")])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team.id).await?[0].id;
    edit_and_publish(app, &user, team.id, id, "Acme, Inc.").await?;
    Ok((user, id))
}

fn review_link(page: &str) -> String {
    // (ai) The flashed link, in the page's JSON (where "/" is written "\/").
    let marker = "\\/review\\/";
    let at = page.find(marker).expect("the page shows the review link");
    let token: String = page[at + marker.len()..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    format!("/review/{token}")
}

#[laravel::test]
async fn a_link_invitation_needs_no_email_sends_none_and_keeps_its_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (user, id) = start_and_publish(&app).await?;
    let page = format!("/agreements/{id}/review-invitations");

    // (ai) Email is still required for an emailed request.
    app.post(&page)
        .acting_as(&user)
        .from(&page)
        .form([("name", "Sam Ortiz"), ("delivery", "email")])
        .await
        .assert_invalid(&["email"]);

    let shown = app
        .post(&page)
        .acting_as(&user)
        .from(&page)
        .form([
            ("name", "Sam Ortiz"),
            ("organization", "Acme, Inc."),
            ("delivery", "link"),
        ])
        .follow_redirects()
        .await
        .text();
    let link = review_link(&shown);
    assert!(mail.queued::<ReviewInvitationEmail>().is_empty());
    app.get(&page)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.by_link", true)
        .equals("review.invitations.0.email", "")
        .equals("review.invitations.0.can_remind", false);

    app.get(&link)
        .await
        .assert_inertia()
        .component("domains/counterparty/Review")
        .equals("review.title", "Acme NDA");

    // (ai) No reminders, by hand or by the scheduler.
    let team = documents::status::team_of_document(id).await?.unwrap();
    let invitation = counterparty::status::page(team, id).await?.unwrap().invitations[0].id;
    app.post(format!("{page}/{invitation}/reminders"))
        .acting_as(&user)
        .from(&page)
        .await
        .assert_session_has(
            "status",
            "You shared a link with Sam Ortiz yourself, so there's no email to remind them with.",
        );
    counterparty::ops::send_due_reminders().await?;
    assert!(mail.queued::<ReviewReminderEmail>().is_empty());

    // (ai) An update for a newer version moves the same link to it, without an email.
    let first = counterparty::status::page(team, id).await?.unwrap().invitations[0]
        .version
        .clone();
    edit_and_publish(&app, &user, team, id, "Acme Holdings, Inc.").await?;
    app.post(format!("{page}/{invitation}/updates"))
        .acting_as(&user)
        .from(&page)
        .form([("note", "")])
        .await
        .assert_redirect();
    assert!(mail.queued::<ReviewUpdateEmail>().is_empty());
    app.get(&link)
        .await
        .assert_inertia()
        .equals("review.newer_version", serde_json::Value::Null);
    assert_ne!(
        counterparty::status::page(team, id).await?.unwrap().invitations[0].version,
        first
    );

    // (ai) Withdrawing stops the link, and says nothing about telling them.
    app.post(format!("{page}/{invitation}/withdrawals"))
        .acting_as(&user)
        .from(&page)
        .form([("note", "")])
        .await
        .assert_session_has("status", "Withdrawn. Sam Ortiz's link no longer opens the agreement.");
    assert!(mail.queued::<ReviewWithdrawnEmail>().is_empty());
    app.get(&link).await.assert_inertia().has_count("review.sections", 0);

    Ok(())
}

#[laravel::test]
async fn an_advisor_cannot_be_invited_by_link(app: Application) -> laravel::Result<()> {
    let (user, id) = start_and_publish(&app).await?;
    let page = format!("/agreements/{id}/review-invitations");
    app.post(&page)
        .acting_as(&user)
        .from(&page)
        .form([("name", "Dana Lee"), ("advisor", "1"), ("delivery", "link")])
        .await
        .assert_session_has(
            "status",
            "Your advisor signs in to review, so they need an email address rather than a link.",
        );
    Ok(())
}
