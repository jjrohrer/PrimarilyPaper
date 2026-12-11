//! (ai) Counterparty review: the other side reads a published version through their emailed link and proposes
//! changes (which arrive as suggestions for the sender to decide on) or says it's ready to sign.

use app::domains::counterparty;
use app::domains::counterparty::mail::{
    ReviewInvitationEmail, ReviewReminderEmail, ReviewUpdateEmail, ReviewWithdrawnEmail,
};
use app::domains::documents::blocks::{Block, BlockKind, Span};
use app::domains::{documents, inbox, suggestions, teams};
use app::models::User;
use laravel::mail;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

struct Started {
    user: User,
    team: Uuid,
    id: Uuid,
}

async fn start_nda(app: &Application) -> laravel::Result<Started> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Acme NDA")])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team.id).await?[0].id;

    Ok(Started {
        user,
        team: team.id,
        id,
    })
}

async fn publish(app: &Application, started: &Started) -> laravel::Result<()> {
    publish_with(app, started, "Acme, Inc.").await
}

async fn publish_with(app: &Application, started: &Started, party: &str) -> laravel::Result<()> {
    let view = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    let mut tree: Vec<Block> = documents::status::blocks_at(view.version_id).await?.unwrap();
    tree.iter_mut()
        .find(|block| block.id == "cover-party-1")
        .unwrap()
        .content = vec![Span::Text { text: party.into() }];
    app.post(format!("/agreements/{}/drafts", started.id))
        .acting_as(&started.user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(&tree).unwrap(),
            "summary": "Filled in the Cover Page",
        }))
        .await
        .assert_redirect();
    app.post(format!("/agreements/{}/versions", started.id))
        .acting_as(&started.user)
        .form([("bump", "minor")])
        .await
        .assert_redirect();

    Ok(())
}

async fn invite(app: &Application, started: &Started) -> laravel::testing::TestResponse {
    let page = format!("/agreements/{}/review-invitations", started.id);
    app.post(&page)
        .acting_as(&started.user)
        .from(&page)
        .form([
            ("name", "Alex Kim"),
            ("email", "Alex@Globex.test"),
            ("organization", "Globex"),
            ("message", "Our standard NDA; flag anything you need changed."),
        ])
        .await
}

fn token_of(url: &str) -> String {
    url.rsplit('/').next().unwrap().to_string()
}

#[laravel::test]
async fn the_other_side_proposes_changes_that_arrive_as_suggestions(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;

    invite(&app, &started).await.assert_session_has(
        "status",
        "Only a published version can be sent for review. Publish a version first.",
    );
    publish(&app, &started).await?;
    invite(&app, &started)
        .await
        .assert_session_has("status", "Review request sent.");
    let sent = mail.queued::<ReviewInvitationEmail>();
    assert_eq!(sent.len(), 1);
    let published = documents::status::published_in_team(started.team, started.id)
        .await?
        .unwrap();
    assert_eq!(sent[0].mailable().hash, published.content_hash);
    let token = token_of(&sent[0].mailable().url);

    app.get(format!("/review/{token}"))
        .await
        .assert_inertia()
        .component("domains/counterparty/Review")
        .equals("review.version", "1.0")
        .equals("review.standard", "Common Paper Mutual Non-Disclosure Agreement")
        .equals("review.fingerprint.hash", published.content_hash.as_str())
        .equals("review.responded", json!(null));
    app.get("/review/not-a-real-token").await.assert_not_found();

    let url = format!("/review/{token}");
    app.post(&url)
        .json(json!({ "ready": false }))
        .await
        .assert_invalid(&["proposals"]);
    let unknown = json!([{ "section_id": "nowhere", "text": "x" }]).to_string();
    app.post(&url)
        .json(json!({ "proposals": unknown }))
        .await
        .assert_invalid(&["proposals"]);

    let clause = published
        .sections
        .iter()
        .find(|section| section.kind == BlockKind::Clause)
        .unwrap()
        .id
        .clone();
    let proposals = json!([
        { "section_id": clause, "effect": "replaces", "text": "Two years, not five.", "reason": "Shorter." },
        { "section_id": "cover-party-1", "text": "Acme Holdings, Inc.", "reason": "Our legal name." }
    ])
    .to_string();
    app.post(&url)
        .json(json!({ "proposals": proposals, "response": "Two small things." }))
        .await
        .assert_redirect();

    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    assert_eq!(clusters.len(), 1);
    assert_eq!(clusters[0].reviewer, "Alex Kim (Globex)");
    assert_eq!(clusters[0].summary, "Two small things.");
    let kinds: Vec<_> = clusters[0].suggestions.iter().map(|each| each.kind).collect();
    assert_eq!(kinds, vec!["add_change", "reword"]);
    assert!(clusters[0].suggestions.iter().all(|each| each.conflict.is_none()));
    assert_eq!(inbox::status::unread_count(&started.user).await?, 1);

    app.get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .component("domains/counterparty/Index")
        .equals("review.invitations.0.email", "alex@globex.test")
        .equals("review.invitations.0.proposals", 2)
        .equals("review.invitations.0.ready_to_sign", false)
        .equals("review.invitations.0.response", "Two small things.");

    // (ai) Accept the Change, reject the new Cover Page value: the draft has the Change, the standard is untouched.
    let ids: Vec<_> = clusters[0].suggestions.iter().map(|each| each.id).collect();
    suggestions::ops::accept(started.team, started.id, &started.user, &ids[..1])
        .await?
        .unwrap();
    suggestions::ops::reject(started.team, started.id, &ids[1..])
        .await?
        .unwrap();
    let current = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    assert!(
        current
            .sections
            .iter()
            .any(|section| section.kind == BlockKind::Change && section.text == "Two years, not five.")
    );
    assert!(!current.canonical_text.contains("Acme Holdings, Inc."));

    // (ai) Tell them: an email listing what was decided, with a fresh link; the old one stops working.
    let page = format!("/agreements/{}/review-invitations", started.id);
    let listing = app.get(&page).acting_as(&started.user).await;
    let listing = listing.assert_inertia();
    let listing = listing
        .equals("review.invitations.0.decisions.0.status", "accepted")
        .equals("review.invitations.0.decisions.1.status", "rejected")
        .equals("review.invitations.0.decisions.1.section", "Cover Page: Party 1")
        .equals("review.invitations.0.newer_version", json!(null));
    let invitation = listing
        .prop("review.invitations.0.id")
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();
    let updates = format!("{page}/{invitation}/updates");
    app.post(&updates)
        .acting_as(&started.user)
        .from(&page)
        .form([("note", "The term is fine at two years.")])
        .await
        .assert_session_has(
            "status",
            "Sent. They have an email with what you decided and a fresh link.",
        );
    let update = mail.queued::<ReviewUpdateEmail>();
    assert_eq!(update.len(), 1);
    let email = update[0].mailable();
    assert!(!email.newer);
    assert_eq!(email.accepted.len(), 1);
    assert!(
        email.accepted[0].contains("Two years, not five."),
        "{:?}",
        email.accepted
    );
    assert_eq!(
        email.declined,
        vec!["Cover Page: Party 1: Acme Holdings, Inc.".to_string()]
    );
    assert_eq!(email.note.as_deref(), Some("The term is fine at two years."));
    app.get(format!("/review/{token}")).await.assert_not_found();
    let token = token_of(&email.url);
    app.get(format!("/review/{token}"))
        .await
        .assert_inertia()
        .equals("review.version", "1.0")
        .equals("review.decisions.0.status", "accepted");

    // (ai) Publish 1.1 with the accepted Change: the next update moves their link to it, for a fresh review.
    app.post(format!("/agreements/{}/versions", started.id))
        .acting_as(&started.user)
        .form([("bump", "minor")])
        .await
        .assert_redirect();
    app.get(&page)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.newer_version", "1.1");
    app.post(&updates)
        .acting_as(&started.user)
        .form([("note", "")])
        .await
        .assert_redirect();
    let queued = mail.queued::<ReviewUpdateEmail>();
    let email = queued[1].mailable();
    assert!(email.newer);
    assert_eq!(email.version, "1.1");
    app.get(format!("/review/{}", token_of(&email.url)))
        .await
        .assert_inertia()
        .equals("review.version", "1.1")
        .equals("review.responded", json!(null))
        .equals("review.decisions.0.status", "accepted");

    Ok(())
}

#[laravel::test]
async fn the_other_side_can_say_it_is_ready_to_sign_and_strangers_see_nothing(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let token = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);

    app.post(format!("/review/{token}"))
        .json(json!({ "ready": true, "response": "Looks good." }))
        .await
        .assert_session_has("status", "Sent: ready to sign.");

    app.get(format!("/review/{token}"))
        .await
        .assert_inertia()
        .equals("review.responded.ready_to_sign", true);
    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    assert!(clusters.is_empty());

    let page = format!("/agreements/{}/review-invitations", started.id);
    let listing = app.get(&page).acting_as(&started.user).await;
    let invitation = listing
        .assert_inertia()
        .prop("review.invitations.0.id")
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();
    app.post(format!("{page}/{invitation}/updates"))
        .acting_as(&started.user)
        .from(&page)
        .form([("note", "")])
        .await
        .assert_session_has(
            "status",
            "There's nothing to tell them yet: they haven't proposed anything, and no newer version is published.",
        );

    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    app.get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn someone_who_has_not_answered_is_reminded_by_hand_or_after_three_quiet_days(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let old = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);
    let page = format!("/agreements/{}/review-invitations", started.id);
    let invitation = app
        .get(&page)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .prop("review.invitations.0.id")
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();
    let remind = format!("{page}/{invitation}/reminders");

    // (ai) Not within a day of the invitation, and never by another team.
    app.post(&remind)
        .acting_as(&started.user)
        .from(&page)
        .await
        .assert_session_has(
            "status",
            "Alex Kim was emailed in the last day. You can remind them once a day.",
        );
    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    app.post(&remind).acting_as(&stranger).await.assert_not_found();

    app.travel(25.hours());
    app.get(&page)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.can_remind", true);
    app.post(&remind)
        .acting_as(&started.user)
        .from(&page)
        .await
        .assert_session_has(
            "status",
            "Reminded Alex Kim. Their new link replaces the one in earlier emails.",
        );
    let reminders = mail.queued::<ReviewReminderEmail>();
    assert_eq!(reminders.len(), 1);
    let new = token_of(&reminders[0].mailable().url);
    app.get(format!("/review/{old}")).await.assert_not_found();
    app.get(format!("/review/{new}"))
        .await
        .assert_inertia()
        .equals("review.title", "Acme NDA");
    let listing = app.get(&page).acting_as(&started.user).await;
    let listing = listing.assert_inertia();
    listing.equals("review.invitations.0.can_remind", false);
    listing.equals("review.invitations.0.reminders", 1);

    // (ai) Automatically: three quiet days after the last email, and two reminders at most in all.
    counterparty::ops::send_due_reminders().await?;
    assert_eq!(
        mail.queued::<ReviewReminderEmail>().len(),
        1,
        "too soon after the last one"
    );
    app.travel(73.hours());
    counterparty::ops::send_due_reminders().await?;
    counterparty::ops::send_due_reminders().await?;
    assert_eq!(mail.queued::<ReviewReminderEmail>().len(), 2);
    app.travel(73.hours());
    counterparty::ops::send_due_reminders().await?;
    assert_eq!(mail.queued::<ReviewReminderEmail>().len(), 2, "two reminders at most");

    // (ai) Once they answer there's no one to remind.
    let latest = token_of(&mail.queued::<ReviewReminderEmail>()[1].mailable().url);
    app.post(format!("/review/{latest}"))
        .json(json!({ "ready": true }))
        .await
        .assert_redirect();
    app.post(&remind)
        .acting_as(&started.user)
        .from(&page)
        .await
        .assert_session_has("status", "Alex Kim has already answered.");

    Ok(())
}

#[laravel::test]
async fn a_withdrawn_invitation_only_says_so_and_takes_no_answer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let token = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);
    let page = format!("/agreements/{}/review-invitations", started.id);
    let invitation = app
        .get(&page)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .prop("review.invitations.0.id")
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();
    let withdraw = format!("{page}/{invitation}/withdrawals");

    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    app.post(&withdraw)
        .acting_as(&stranger)
        .form([("note", "")])
        .await
        .assert_not_found();

    app.post(&withdraw)
        .acting_as(&started.user)
        .from(&page)
        .form([("note", "We went another way.")])
        .await
        .assert_session_has(
            "status",
            "Withdrawn. Alex Kim's link no longer opens the agreement, and they've been told.",
        );
    let told = mail.queued::<ReviewWithdrawnEmail>();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].mailable().note.as_deref(), Some("We went another way."));

    let view = app.get(format!("/review/{token}")).await;
    let view = view.assert_inertia();
    view.has_count("review.sections", 0);
    view.prop("review.withdrawn_at").and_then(|at| at.as_str()).unwrap();
    app.post(format!("/review/{token}"))
        .json(json!({ "ready": true }))
        .await
        .assert_invalid(&["proposals"]);

    let listing = app.get(&page).acting_as(&started.user).await;
    let listing = listing.assert_inertia();
    listing.equals("review.invitations.0.can_remind", false);
    listing
        .prop("review.invitations.0.withdrawn_at")
        .and_then(|at| at.as_str())
        .unwrap();
    for (path, said) in [
        ("withdrawals", "This invitation was already withdrawn."),
        (
            "reminders",
            "You withdrew this invitation, so there's no one to remind.",
        ),
        ("updates", "You withdrew this invitation, so there's no one to update."),
    ] {
        app.post(format!("{page}/{invitation}/{path}"))
            .acting_as(&started.user)
            .from(&page)
            .form([("note", "")])
            .await
            .assert_session_has("status", said);
    }
    assert!(mail.queued::<ReviewReminderEmail>().is_empty());
    counterparty::ops::send_due_reminders().await?;
    app.travel(100.hours());
    counterparty::ops::send_due_reminders().await?;
    assert!(
        mail.queued::<ReviewReminderEmail>().is_empty(),
        "no reminders after withdrawing"
    );

    Ok(())
}

#[laravel::test]
async fn someone_invited_who_has_an_account_reviews_from_their_inbox(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    let alex = create_alex().await?;
    invite(&app, &started).await.assert_redirect();

    let notes = inbox::status::recent(&alex, 10).await?;
    assert_eq!(notes[0].title, "Please review Acme NDA");
    let link = notes[0].link.clone().unwrap();
    assert!(link.starts_with("/review-requests/"));

    // (ai) Only the person invited, by their account's email.
    let stranger = User::factory().create().await?;
    app.get(&link).acting_as(&stranger).await.assert_not_found();
    app.post(&link)
        .acting_as(&stranger)
        .json(json!({ "ready": true }))
        .await
        .assert_not_found();

    app.get(&link)
        .acting_as(&alex)
        .await
        .assert_inertia()
        .component("domains/counterparty/Review")
        .equals("review.action", link.as_str())
        .equals("review.title", "Acme NDA");
    let list = app.get("/agreements").acting_as(&alex).await;
    let list = list.assert_inertia();
    list.equals("to_review.0.title", "Acme NDA");
    list.equals("to_review.0.invitation_id", link.rsplit('/').next().unwrap());
    app.post(&link)
        .acting_as(&alex)
        .json(json!({ "ready": true, "response": "Fine by us." }))
        .await
        .assert_session_has("status", "Sent: ready to sign.");
    assert!(
        inbox::status::recent(&alex, 10).await?.is_empty(),
        "answered, so filed away"
    );
    assert!(
        inbox::status::archived(&alex, 10).await?[0].read,
        "and kept under Archived"
    );
    app.get("/agreements")
        .acting_as(&alex)
        .await
        .assert_inertia()
        .equals("to_review", json!([]));

    // (ai) Updates and a withdrawal reach them in the app too.
    let page = format!("/agreements/{}/review-invitations", started.id);
    let invitation = link.rsplit('/').next().unwrap().to_string();
    publish_with(&app, &started, "Acme Holdings, Inc.").await?;
    app.post(format!("{page}/{invitation}/updates"))
        .acting_as(&started.user)
        .from(&page)
        .form([("note", "")])
        .await
        .assert_redirect();
    app.post(format!("{page}/{invitation}/withdrawals"))
        .acting_as(&started.user)
        .from(&page)
        .form([("note", "")])
        .await
        .assert_redirect();
    let titles: Vec<String> = inbox::status::recent(&alex, 10)
        .await?
        .into_iter()
        .map(|note| note.title)
        .collect();
    let sender = started.user.name.clone();
    assert_eq!(
        titles,
        vec![
            format!("{sender} withdrew the request to review Acme NDA"),
            format!("{sender} answered your review of Acme NDA"),
        ]
    );
    app.get(&link)
        .acting_as(&alex)
        .await
        .assert_inertia()
        .has_count("review.sections", 0);

    Ok(())
}

async fn create_alex() -> laravel::Result<User> {
    laravel::model::create!(User::factory() { email: "alex@globex.test", name: "Alex Kim" }).await
}

#[laravel::test]
async fn someone_who_signs_up_later_finds_the_review_request(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();

    let password = "correct-horse-battery-staple";
    app.post("/register")
        .form([
            ("name", "Alex Kim"),
            ("email", "alex@globex.test"),
            ("password", password),
            ("password_confirmation", password),
        ])
        .await
        .assert_redirect();
    let alex = User::first_where(User::email.eq("alex@globex.test")).await?.unwrap();
    let notes = inbox::status::recent(&alex, 10).await?;
    assert!(notes.iter().any(|note| note.title == "Please review Acme NDA"));

    Ok(())
}

#[laravel::test]
async fn a_second_review_shows_the_senders_comments_and_what_changed_since(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let token = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);
    let proposals =
        json!([{ "section_id": "cover-party-1", "text": "Acme Holdings, Inc.", "reason": "Our legal name." }])
            .to_string();
    app.post(format!("/review/{token}"))
        .json(json!({ "proposals": proposals }))
        .await
        .assert_redirect();

    // (ai) The sender comments on their proposals, publishes a new version and sends an update with a note.
    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    app.post(format!(
        "/agreements/{}/clusters/{}/comments",
        started.id, clusters[0].id
    ))
    .acting_as(&started.user)
    .form([("body", "Could we keep the short name?")])
    .await
    .assert_redirect();
    publish_with(&app, &started, "Acme Holdings, Inc.").await?;
    let page = format!("/agreements/{}/review-invitations", started.id);
    let invitation = app
        .get(&page)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .prop("review.invitations.0.id")
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();
    app.post(format!("{page}/{invitation}/updates"))
        .acting_as(&started.user)
        .from(&page)
        .form([("note", "Here's 1.2 with your name.")])
        .await
        .assert_redirect();

    let fresh = token_of(&mail.queued::<ReviewUpdateEmail>()[0].mailable().url);
    let review = app.get(format!("/review/{fresh}")).await;
    let review = review.assert_inertia();
    review
        .equals("review.notes.0.body", "Could we keep the short name?")
        .equals("review.message", "Here's 1.2 with your name.")
        .equals("review.changes_since.since", "1.0")
        .has_count("review.changes_since.changes", 1);

    // (ai) Sent the new version to sign, the reviewer's sign page says what changed since their review and what
    // became of their proposal, so going straight from the email to signing doesn't skip it.
    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .form([
            ("signers[0][party]", "Party 2"),
            ("signers[0][name]", "Alex Kim"),
            ("signers[0][email]", "alex@globex.test"),
        ])
        .await
        .assert_redirect();
    let sent = mail.queued::<app::domains::signing::mail::SignatureRequestEmail>();
    let sign = app.get(format!("/sign/{}", token_of(&sent[0].mailable().url))).await;
    sign.assert_inertia()
        .equals("signing.since_review.since", "1.0")
        .has_count("signing.since_review.changes", 1)
        .has_count("signing.since_review.decisions", 1);

    Ok(())
}

#[laravel::test]
async fn versions_compare_the_newest_with_the_last_major_or_any_earlier_one(app: Application) -> laravel::Result<()> {
    let started = start_nda(&app).await?;
    publish_with(&app, &started, "Acme, Inc.").await?;
    publish_with(&app, &started, "Acme Holdings, Inc.").await?;
    publish_with(&app, &started, "Acme Group, Inc.").await?;
    let versions = format!("/agreements/{}/versions", started.id);

    let page = app.get(&versions).acting_as(&started.user).await;
    let page = page.assert_inertia();
    page.equals("publications.comparison.from", "1.0")
        .equals("publications.comparison.to", "1.2")
        .equals("publications.published.2.major", true)
        .equals("publications.published.0.major", false);
    app.get(format!("{versions}?compare=1.1"))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("publications.comparison.from", "1.1");

    Ok(())
}

#[laravel::test]
async fn inviting_the_same_person_again_continues_their_review(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let token = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);
    app.post(format!("/review/{token}"))
        .json(json!({ "ready": true }))
        .await
        .assert_redirect();
    publish_with(&app, &started, "Acme Holdings, Inc.").await?;

    invite(&app, &started).await.assert_session_has(
        "status",
        "They already had a review request, so we sent an update on it instead, with a fresh link and what changed since they last looked.",
    );
    assert_eq!(mail.queued::<ReviewInvitationEmail>().len(), 1, "no second invitation");
    let update = mail.queued::<ReviewUpdateEmail>();
    assert_eq!(update.len(), 1);
    app.get(format!("/review/{}", token_of(&update[0].mailable().url)))
        .await
        .assert_inertia()
        .equals("review.changes_since.since", "1.0");
    app.get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .has_count("review.invitations", 1);

    Ok(())
}

/// (ai) Sets one Cover Page field in a new draft and publishes it, as a sender editing after accepting a proposal.
async fn publish_field(app: &Application, started: &Started, field: &str, value: &str) -> laravel::Result<()> {
    let view = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    let mut tree: Vec<Block> = documents::status::blocks_at(view.version_id).await?.unwrap();
    tree.iter_mut().find(|block| block.id == field).unwrap().content = vec![Span::Text { text: value.into() }];
    app.post(format!("/agreements/{}/drafts", started.id))
        .acting_as(&started.user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(&tree).unwrap(),
            "summary": "Edited the Cover Page",
        }))
        .await
        .assert_redirect();
    app.post(format!("/agreements/{}/versions", started.id))
        .acting_as(&started.user)
        .form([("bump", "minor")])
        .await
        .assert_redirect();
    Ok(())
}

// (ai) A lawyer's finding: the sender accepted "Acme Holdings, Inc.", then changed it before publishing, and the
// update still said "Accepted: Acme Holdings, Inc.". Decisions are judged against the published text.
#[laravel::test]
async fn decisions_say_what_the_published_version_actually_says(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let token = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);
    let proposals = json!([
        { "section_id": "cover-party-1", "text": "Acme Holdings, Inc.", "reason": "Our legal name." },
        { "section_id": "cover-party-2", "text": "Globex Corporation", "reason": "Their legal name." }
    ])
    .to_string();
    app.post(format!("/review/{token}"))
        .json(json!({ "proposals": proposals, "response": "Names." }))
        .await
        .assert_redirect();

    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    let ids: Vec<_> = clusters[0].suggestions.iter().map(|each| each.id).collect();
    suggestions::ops::accept(started.team, started.id, &started.user, &ids[..1])
        .await?
        .unwrap();
    suggestions::ops::reject(started.team, started.id, &ids[1..])
        .await?
        .unwrap();

    // (ai) Accepted into a draft, not yet published: it says so, so they don't expect it in the newest version.
    let page = format!("/agreements/{}/review-invitations", started.id);
    app.get(&page)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.decisions.0.outcome", "accepted_not_published");

    // (ai) Then the sender edits the accepted field and takes the rejected one's wording, and publishes.
    publish_field(&app, &started, "cover-party-1", "Acme Holdings LLC").await?;
    publish_field(&app, &started, "cover-party-2", "Globex Corporation").await?;
    app.get(&page)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.decisions.0.outcome", "accepted_with_changes")
        .equals("review.invitations.0.decisions.0.published_text", "Acme Holdings LLC")
        .equals("review.invitations.0.decisions.1.outcome", "adopted");
    Ok(())
}

// (ai) A lawyer's finding: counsel who reviewed it heard nothing when everyone signed. They now get the executed
// copy (the same email signers get) and their agreement list says it's signed.
#[laravel::test]
async fn counsel_who_reviewed_gets_the_executed_copy(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let counsel = create_alex().await?;
    // (ai) Counsel can print the version under review, download it as a PDF, and get its exact text.
    let review = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);
    app.get(format!("/review/{review}/printout"))
        .await
        .assert_inertia()
        .component("domains/verification/Printout");
    app.get(format!("/review/{review}/pdf")).await.assert_ok();
    app.get(format!("/review/{review}/text")).await.assert_ok();

    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .form([
            ("signers[0][party]", "Party 2"),
            ("signers[0][name]", "Pat Lee"),
            ("signers[0][email]", "pat@globex.test"),
        ])
        .await
        .assert_redirect();
    let sent = mail.queued::<app::domains::signing::mail::SignatureRequestEmail>();
    app.post(format!("/sign/{}", token_of(&sent[0].mailable().url)))
        .form([("name", "Pat Lee"), ("consent", "1")])
        .await
        .assert_redirect();

    let copies = mail.queued::<app::domains::signing::mail::SignedCopyEmail>();
    assert!(
        copies
            .iter()
            .any(|copy| copy.to().iter().any(|to| to.email() == "alex@globex.test")),
        "counsel should get the executed copy"
    );
    app.get("/agreements")
        .acting_as(&counsel)
        .await
        .assert_inertia()
        .equals("shared.0.state", "Signed by all parties (version 1.0)");
    // (ai) The review is closed: its page says so instead of offering the form, and the sender's page shows a note.
    app.get(format!("/review/{review}"))
        .await
        .assert_inertia()
        .equals("review.signed", true);
    app.get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.signed_version", "1.0");
    // (ai) No "please review" to-do is left in counsel's inbox.
    assert_eq!(inbox::status::unread_count(&counsel).await?, 1);
    // (ai) Asking for a review of a version everyone has signed is refused: a new version comes first.
    let page = format!("/agreements/{}/review-invitations", started.id);
    app.post(&page)
        .acting_as(&started.user)
        .from(&page)
        .form([("name", "Morgan Chen"), ("email", "morgan@northwind.test")])
        .await
        .assert_session_has(
            "status",
            "Version 1.0 is already signed by all parties. Publish a new version to request a review.",
        );
    Ok(())
}

// (ai) Lawyer review 9 and 11: counsel names who signs for their side, and the sender's signer form starts from it;
// the MNDA's Cover Page has notice addresses (its Section 11 sends notices to them), which the form starts from too.
#[laravel::test]
async fn counsel_names_the_signer_and_notice_addresses_come_from_the_cover_page(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    publish_field(&app, &started, "cover-party-2-notice-address", "legal@globex.test").await?;
    invite(&app, &started).await.assert_redirect();
    let token = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);

    // (ai) The fields start with the reviewer themselves.
    app.get(format!("/review/{token}"))
        .await
        .assert_inertia()
        .equals("review.signatory.email", "alex@globex.test");

    // (ai) Counsel who only proposes changes names no signer, even with the fields sent along (as the page once did).
    let proposals =
        json!([{ "section_id": "cover-party-1", "text": "Acme Holdings, Inc.", "reason": "Legal name." }]).to_string();
    app.post(format!("/review/{token}"))
        .json(json!({
            "proposals": proposals,
            "signatory_name": "Alex Kim",
            "signatory_email": "alex@globex.test",
        }))
        .await
        .assert_redirect();
    app.get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("signing.sendable.named_signer", json!(null));

    app.post(format!("/review/{token}"))
        .json(json!({
            "ready": true,
            "signatory_name": "Pat Lee",
            "signatory_email": "Pat@Globex.test",
            "signatory_title": "CEO",
        }))
        .await
        .assert_session_has("status", "Sent: ready to sign.");

    app.get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("signing.sendable.named_signer.name", "Pat Lee")
        .equals("signing.sendable.named_signer.email", "pat@globex.test")
        .equals("signing.sendable.named_signer.title", "CEO")
        .equals("signing.sendable.named_signer.organization", "Globex")
        .equals("signing.sendable.parties.1.notice_address", "legal@globex.test")
        .equals("signing.sendable.parties.1.notice_on_cover", true);

    // (ai) A different address posted with the form can't override the Cover Page's.
    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .form([
            ("signers[0][party]", "Party 2"),
            ("signers[0][name]", "Pat Lee"),
            ("signers[0][email]", "pat@globex.test"),
            ("signers[0][notice_address]", "attacker@evil.test"),
        ])
        .await
        .assert_redirect();
    let sent = mail.queued::<app::domains::signing::mail::SignatureRequestEmail>();
    app.get(format!("/sign/{}", token_of(&sent[0].mailable().url)))
        .await
        .assert_inertia()
        .equals("signing.me.notice_address", "legal@globex.test");
    Ok(())
}

// (ai) Lawyer review #10: a rejection can carry a reason, which the reviewer sees as a note, and can be undone.
#[laravel::test]
async fn a_rejection_can_say_why_and_be_undone(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let token = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);
    let proposals =
        json!([{ "section_id": "cover-party-1", "text": "Acme Holdings, Inc.", "reason": "Our legal name." }])
            .to_string();
    app.post(format!("/review/{token}"))
        .json(json!({ "proposals": proposals }))
        .await
        .assert_redirect();
    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    let action = format!(
        "/agreements/{}/suggestions/{}",
        started.id, clusters[0].suggestions[0].id
    );

    app.put(&action)
        .acting_as(&started.user)
        .form([
            ("decision", "reject"),
            ("reason", "Acme, Inc. is the contracting entity."),
        ])
        .await
        .assert_session_has("status", "Rejected 1 suggestion.");
    // (ai) The reason sits on the proposal it answers, not in a separate thread.
    let review = counterparty::status::for_reviewer(counterparty::ReviewerKey::Token(&token))
        .await?
        .unwrap();
    assert_eq!(
        review.decisions[0].answer.as_deref(),
        Some("Acme, Inc. is the contracting entity.")
    );
    assert!(review.notes.is_empty(), "{:?}", review.notes);

    app.put(&action)
        .acting_as(&started.user)
        .form([("decision", "reopen")])
        .await
        .assert_session_has("status", "Reopened 1 suggestion.");
    let review = counterparty::status::for_reviewer(counterparty::ReviewerKey::Token(&token))
        .await?
        .unwrap();
    assert_eq!(review.decisions[0].answer, None);
    assert_eq!(review.decisions[0].outcome, counterparty::Outcome::Open);
    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    assert_eq!(clusters[0].suggestions[0].status, suggestions::SuggestionStatus::Open);
    Ok(())
}

// (ai) Lawyer review #6: a signer sent the agreement cold can ask to review it first. They land on their own
// review page, the sender is told, and the signing request stays open.
#[laravel::test]
async fn a_cold_signer_can_review_first_and_still_sign(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .form([
            ("signers[0][party]", "Party 2"),
            ("signers[0][name]", "Pat Lee"),
            ("signers[0][email]", "pat@globex.test"),
        ])
        .await
        .assert_redirect();
    let sign = token_of(
        &mail.queued::<app::domains::signing::mail::SignatureRequestEmail>()[0]
            .mailable()
            .url,
    );

    let response = app.post(format!("/sign/{sign}/review")).await;
    let location = response.header("location").unwrap_or_default().to_string();
    assert!(location.contains("/review/"), "{location}");
    app.get(
        location
            .split_once("/review/")
            .map(|(_, token)| format!("/review/{token}"))
            .unwrap(),
    )
    .await
    .assert_inertia()
    .component("domains/counterparty/Review");
    assert_eq!(inbox::status::unread_count(&started.user).await?, 1);

    // (ai) The sender publishes 1.1 after the review: the 1.0 request says so, and signing 1.0 takes a deliberate
    // confirmation (a lawyer nearly signed 1.0 believing the accepted change was in it).
    publish_field(&app, &started, "cover-governing-law", "Texas").await?;
    app.get(format!("/sign/{sign}"))
        .await
        .assert_inertia()
        .equals("signing.superseded_by", "1.1");
    app.post(format!("/sign/{sign}"))
        .form([("name", "Pat Lee"), ("consent", "1")])
        .await
        .assert_session_has(
            "status",
            "Version 1.1 has been published since this request for version 1.0 was sent. Confirm that you are signing version 1.0 to continue.",
        );
    app.post(format!("/sign/{sign}"))
        .form([("name", "Pat Lee"), ("consent", "1"), ("older", "1")])
        .await
        .assert_session_has(
            "status",
            "Signed. All parties have signed; the signed copy has been emailed to you.",
        );
    Ok(())
}

// (ai) A tester published and signed two blank Cover Page fields ("not filled in"): the Versions page lists blank
// fields so publishing them is a deliberate choice.
#[laravel::test]
async fn the_versions_page_lists_blank_cover_page_fields(app: Application) -> laravel::Result<()> {
    let started = start_nda(&app).await?;
    let page = app
        .get(format!("/agreements/{}/versions", started.id))
        .acting_as(&started.user)
        .await;
    let blank = page.assert_inertia().prop("blank_fields").cloned().unwrap_or_default();
    let blank: Vec<String> = serde_json::from_value(blank)?;
    assert!(blank.contains(&"Party 1".to_string()), "{blank:?}");
    assert!(blank.contains(&"Party 2 Notice Address".to_string()), "{blank:?}");
    Ok(())
}

#[laravel::test]
async fn a_reviewers_draft_is_saved_on_the_server_and_reaches_no_one_until_sent(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let token = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);
    let url = format!("/review/{token}");
    let published_versions = documents::status::published_in_team(started.team, started.id)
        .await?
        .unwrap()
        .version;

    let draft = json!({
        "proposals": [{ "section_id": "cover-party-1", "text": "Acme Holdings, Inc.", "reason": "Legal name." }],
        "note": "One thing so far.",
        "open": { "section_id": "cover-party-2", "text": "Globex Corp", "reason": "" }
    })
    .to_string();
    app.put(format!("{url}/draft"))
        .json(json!({ "draft": draft }))
        .await
        .assert_inertia()
        .component("domains/counterparty/Review")
        .equals("review.draft.note", "One thing so far.");

    // (ai) Another device, a private window or a colleague with the same link finds it.
    app.get(&url)
        .await
        .assert_inertia()
        .equals("review.draft.proposals.0.text", "Acme Holdings, Inc.")
        .equals("review.draft.open.text", "Globex Corp");

    // (ai) A draft is not an answer and not a version: the sender sees nothing.
    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    assert!(clusters.is_empty());
    assert_eq!(inbox::status::unread_count(&started.user).await?, 0);
    assert_eq!(
        documents::status::published_in_team(started.team, started.id)
            .await?
            .unwrap()
            .version,
        published_versions
    );
    app.get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.proposals", 0);

    app.put(format!("{url}/draft"))
        .json(json!({ "draft": "not json" }))
        .await
        .assert_invalid(&["draft"]);
    // (ai) A reload of the draft address lands back on the review.
    app.get(format!("{url}/draft")).await.assert_redirect_to(&url);
    app.put("/review/not-a-real-token/draft")
        .json(json!({ "draft": "{}" }))
        .await
        .assert_not_found();

    // (ai) Sending is the answer; the draft is then done with.
    let proposals =
        json!([{ "section_id": "cover-party-1", "text": "Acme Holdings, Inc.", "reason": "Legal name." }]).to_string();
    app.post(&url)
        .json(json!({ "proposals": proposals, "response": "One thing." }))
        .await
        .assert_redirect();
    app.get(&url).await.assert_inertia().equals("review.draft", json!(null));

    Ok(())
}

#[laravel::test]
async fn a_reviewer_on_an_old_version_moves_to_the_new_one_and_a_stale_ready_says_so(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app).await?;
    publish(&app, &started).await?;
    invite(&app, &started).await.assert_redirect();
    let token = token_of(&mail.queued::<ReviewInvitationEmail>()[0].mailable().url);
    publish_with(&app, &started, "Acme Holdings, Inc.").await?;

    // (ai) Their link still shows 1.0, and says 1.1 is out.
    app.get(format!("/review/{token}"))
        .await
        .assert_inertia()
        .equals("review.version", "1.0")
        .equals("review.newer_version", "1.1");

    // (ai) A "ready" from a tab opened before 1.1 is recorded, but never reads as approval of 1.1.
    app.post(format!("/review/{token}"))
        .json(json!({ "ready": true }))
        .await
        .assert_session_has("status", "Sent: ready to sign version 1.0 (1.1 is current).");
    app.get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.ready_to_sign", true)
        .equals("review.invitations.0.version", "1.0")
        .equals("review.invitations.0.newer_version", "1.1");
    let titles: Vec<String> = inbox::status::recent(&started.user, 10)
        .await?
        .into_iter()
        .map(|item| item.title)
        .collect();
    assert!(
        titles
            .iter()
            .any(|title| title == "Alex Kim (Globex) is ready to sign version 1.0 of Acme NDA (1.1 is current)"),
        "{titles:?}"
    );

    // (ai) Moving keeps their link, clears the stale answer and shows what changed since 1.0.
    app.post(format!("/review/{token}/newest"))
        .await
        .assert_session_has("status", "Now reviewing version 1.1.");
    app.get(format!("/review/{token}"))
        .await
        .assert_inertia()
        .equals("review.version", "1.1")
        .equals("review.newer_version", json!(null))
        .equals("review.responded", json!(null))
        .equals("review.changes_since.since", "1.0");
    app.get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.ready_to_sign", false)
        .equals("review.invitations.0.newer_version", json!(null));

    Ok(())
}
