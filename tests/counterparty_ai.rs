//! (ai) Counterparty review: the other side reads a published version through their emailed link and proposes
//! changes (which arrive as suggestions for the sender to decide on) or says it's ready to sign.

use app::domains::counterparty::mail::ReviewInvitationEmail;
use app::domains::documents::blocks::{Block, BlockKind, Span};
use app::domains::{documents, inbox, suggestions, teams};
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
    let view = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    let mut tree: Vec<Block> = documents::status::blocks_at(view.version_id).await?.unwrap();
    tree.iter_mut()
        .find(|block| block.id == "cover-party-1")
        .unwrap()
        .content = vec![Span::Text {
        text: "Acme, Inc.".into(),
    }];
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
        "Publish a version first: the other side reviews a fixed, published version.",
    );
    publish(&app, &started).await?;
    invite(&app, &started)
        .await
        .assert_session_has("status", "Sent. They have an email with a link to read it and respond.");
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

    // (ai) Accepting saves a draft with the Change and the new Cover Page value; the standard stays as it was.
    let ids: Vec<_> = clusters[0].suggestions.iter().map(|each| each.id).collect();
    suggestions::ops::accept(started.team, started.id, &started.user, &ids)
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
    assert!(current.canonical_text.contains("Acme Holdings, Inc."));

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
        .assert_session_has("status", "Thanks. We've told them you're ready to sign.");

    app.get(format!("/review/{token}"))
        .await
        .assert_inertia()
        .equals("review.responded.ready_to_sign", true);
    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    assert!(clusters.is_empty());

    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    app.get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}
