//! (ai) The sender's own advisor (their lawyer): asked from the review page, they sign in, see only that agreement,
//! propose changes that arrive as "Dana Lee (your advisor)", and are never asked who signs or whether it's ready.

use app::domains::counterparty::mail::{AdvisorInvitationEmail, ReviewInvitationEmail};
use app::domains::documents::blocks::{Block, Span};
use app::domains::{counterparty, documents, inbox, suggestions, teams};
use app::models::User;
use laravel::mail;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

struct Started {
    user: User,
    team: Uuid,
    id: Uuid,
}

async fn start_and_publish(app: &Application, name: &str) -> laravel::Result<Started> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Vendor", true).await?;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", name)])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team.id).await?[0].id;
    let view = documents::status::current_in_team(team.id, id).await?.unwrap();
    let mut tree: Vec<Block> = documents::status::blocks_at(view.version_id).await?.unwrap();
    tree.iter_mut()
        .find(|block| block.id == "cover-party-1")
        .unwrap()
        .content = vec![Span::Text {
        text: "Acme, Inc.".into(),
    }];
    app.post(format!("/agreements/{id}/drafts"))
        .acting_as(&user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(&tree).unwrap(),
            "summary": "Filled in the Cover Page",
        }))
        .await
        .assert_redirect();
    app.post(format!("/agreements/{id}/versions"))
        .acting_as(&user)
        .form([("bump", "minor")])
        .await
        .assert_redirect();

    Ok(Started {
        user,
        team: team.id,
        id,
    })
}

#[laravel::test]
async fn an_advisor_suggests_changes_without_being_asked_to_sign_and_sees_only_that_agreement(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_and_publish(&app, "Acme CSA").await?;
    let page = format!("/agreements/{}/review-invitations", started.id);
    let dana = laravel::model::create!(User::factory() { email: "dana@lawfirm.test", name: "Dana Lee" }).await?;

    app.post(&page)
        .acting_as(&started.user)
        .from(&page)
        .form([
            ("name", "Dana Lee"),
            ("email", "dana@lawfirm.test"),
            ("advisor", "1"),
            ("message", "Can you check the liability cap?"),
        ])
        .await
        .assert_session_has("status", "Asked Dana Lee for advice.");
    assert!(mail.queued::<ReviewInvitationEmail>().is_empty());
    let sent = mail.queued::<AdvisorInvitationEmail>();
    assert_eq!(sent.len(), 1);
    // (ai) Their email opens their account's page, never a link that works without signing in.
    let link = sent[0].mailable().url.clone();
    let path = format!("/review-requests/{}", link.rsplit('/').next().unwrap());
    assert!(link.ends_with(&path));
    assert_eq!(
        inbox::status::recent(&dana, 10).await?[0].title,
        "Your advice on Acme CSA"
    );
    app.get("/agreements")
        .acting_as(&dana)
        .await
        .assert_inertia()
        .equals("to_review.0.advisor", true);

    app.get(&page)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.advisor", true);
    app.get(&path)
        .acting_as(&dana)
        .await
        .assert_inertia()
        .component("domains/counterparty/Review")
        .equals("review.advisor", true)
        .equals("review.title", "Acme CSA");

    // (ai) "Ready to sign" isn't theirs to say: with nothing proposed and no note, there's no answer.
    app.post(&path)
        .acting_as(&dana)
        .json(json!({ "ready": true, "signatory_name": "Dana Lee", "signatory_email": "dana@lawfirm.test" }))
        .await
        .assert_invalid(&["proposals"]);
    app.post(&path)
        .acting_as(&dana)
        .json(json!({ "ready": true, "response": "Looks fine to me.", "signatory_name": "Dana Lee", "signatory_email": "dana@lawfirm.test" }))
        .await
        .assert_session_has("status", "Sent: your note.");
    app.get(&page)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("review.invitations.0.ready_to_sign", false)
        .equals("review.invitations.0.response", "Looks fine to me.");
    assert!(counterparty::status::named_signatory(started.id).await?.is_none());

    let proposals =
        json!([{ "section_id": "cover-party-1", "text": "Acme Holdings, Inc.", "reason": "The contracting entity." }])
            .to_string();
    app.post(&path)
        .acting_as(&dana)
        .json(json!({ "proposals": proposals }))
        .await
        .assert_session_has("status", "Sent: 1 proposed change.");
    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    assert_eq!(clusters[0].reviewer, "Dana Lee (your advisor)");
    assert_eq!(clusters[0].client, "advisor review");
    assert!(
        inbox::status::recent(&started.user, 10)
            .await?
            .iter()
            .any(|note| note.title == "Dana Lee (your advisor) proposed 1 change to Acme CSA")
    );

    // (ai) Advising on one agreement opens nothing else of the team's: not its editor, versions, signing or requests.
    for denied in [
        format!("/agreements/{}/edit", started.id),
        format!("/agreements/{}/versions", started.id),
        format!("/agreements/{}/signatures", started.id),
        format!("/agreements/{}/suggestions", started.id),
        page.clone(),
        format!("/teams/{}", started.team),
    ] {
        app.get(&denied).acting_as(&dana).await.assert_not_found();
    }
    app.post(format!("/agreements/{}/versions", started.id))
        .acting_as(&dana)
        .form([("bump", "minor")])
        .await
        .assert_not_found();
    app.post(&page)
        .acting_as(&dana)
        .form([("name", "Someone"), ("email", "someone@example.test")])
        .await
        .assert_not_found();
    let list = app.get("/agreements").acting_as(&dana).await;
    list.assert_inertia().equals("agreements", json!([]));

    // (ai) Removing them closes their page.
    let invitation = path.rsplit('/').next().unwrap().to_string();
    app.post(format!("{page}/{invitation}/withdrawals"))
        .acting_as(&started.user)
        .from(&page)
        .form([("note", "")])
        .await
        .assert_session_has(
            "status",
            "Removed. Dana Lee can no longer open this agreement, and they've been told.",
        );
    app.get(&path)
        .acting_as(&dana)
        .await
        .assert_inertia()
        .has_count("review.sections", 0);
    app.post(&path)
        .acting_as(&dana)
        .json(json!({ "proposals": proposals }))
        .await
        .assert_invalid(&["proposals"]);

    Ok(())
}
