//! (ai) Lawyer review, round 4 (2026-12-10): how Changes are named, numbered and confirmed, a reviewer walking away,
//! and clashing proposals.

use app::domains::counterparty::mail::ReviewInvitationEmail;
use app::domains::documents;
use app::domains::documents::blocks::{Amendment, Block, BlockKind, Effect, Span};
use app::domains::teams;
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

/// (ai) A Mutual NDA with its first party filled in and the given Changes, published as 1.0.
async fn publish_nda(app: &Application, changes: &[(&str, Effect, &str)]) -> laravel::Result<Started> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Globex NDA")])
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
    let clauses: Vec<String> = view
        .sections
        .iter()
        .filter(|section| section.kind == BlockKind::Clause && section.depth == 1)
        .map(|section| section.id.clone())
        .collect();
    for (index, (id, effect, body)) in changes.iter().enumerate() {
        tree.push(Block {
            id: (*id).into(),
            kind: BlockKind::Change,
            heading: None,
            content: vec![Span::Text { text: (*body).into() }],
            children: vec![],
            amends: Some(Amendment {
                target: clauses[index].clone(),
                effect: *effect,
            }),
        });
    }
    app.post(format!("/agreements/{id}/drafts"))
        .acting_as(&user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(&tree).unwrap(),
            "summary": "Cover Page and Changes",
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

/// (ai) Invites someone by link and returns the token from their email.
async fn invite(app: &Application, started: &Started, name: &str, email: &str, mail: &mail::MailFake) -> String {
    let page = format!("/agreements/{}/review-invitations", started.id);
    app.post(&page)
        .acting_as(&started.user)
        .from(&page)
        .form([("name", name), ("email", email)])
        .await
        .assert_redirect();
    let sent = mail.queued::<ReviewInvitationEmail>();
    sent.last()
        .unwrap()
        .mailable()
        .url
        .rsplit('/')
        .next()
        .unwrap()
        .to_string()
}

#[laravel::test]
async fn a_proposal_on_an_existing_change_names_it_by_number_not_its_id(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = publish_nda(&app, &[("change-0de22a7e", Effect::Replaces, "Two years.")]).await?;
    let token = invite(&app, &started, "Morgan Lee", "morgan@globex.test", &mail).await;

    let proposals =
        json!([{ "section_id": "change-0de22a7e", "text": "Three years.", "reason": "Longer." }]).to_string();
    app.post(format!("/review/{token}"))
        .json(json!({ "proposals": proposals }))
        .await
        .assert_session_has("status", "Sent: 1 proposed change.");

    app.get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals(
            "review.invitations.0.decisions.0.section",
            "Change 1 (replaces Section 1)",
        );

    Ok(())
}

#[laravel::test]
async fn accepting_one_of_two_clashing_proposals_says_so_and_tells_the_other_reviewer_why(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = publish_nda(&app, &[]).await?;
    let alex = invite(&app, &started, "Alex Kim", "alex@hooli.test", &mail).await;
    let priya = invite(&app, &started, "Priya Shah", "priya@hooli.test", &mail).await;
    for (token, value) in [(&alex, "Hooli, Inc."), (&priya, "Hooli Holdings, Inc.")] {
        let proposals = json!([{ "section_id": "cover-party-1", "text": value, "reason": "Legal name." }]).to_string();
        app.post(format!("/review/{token}"))
            .json(json!({ "proposals": proposals }))
            .await
            .assert_session_has("status", "Sent: 1 proposed change.");
    }

    let base = format!("/agreements/{}/suggestions", started.id);
    let page = app.get(&base).acting_as(&started.user).await;
    let page = page.assert_inertia();
    // (ai) Newest cluster first: Priya's, then Alex's; each names the other.
    page.equals("clusters.0.suggestions.0.competing", json!(["Alex Kim"]));
    page.equals("clusters.1.suggestions.0.competing", json!(["Priya Shah"]));
    let (_, clusters) = app::domains::suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    let priyas = clusters[0].suggestions[0].id;

    app.put(format!("{base}/{priyas}"))
        .acting_as(&started.user)
        .from(&base)
        .form([("decision", "accept"), ("reason", "We contract with the holding company.")])
        .await
        .assert_session_has(
            "status",
            "Accepted 1 suggestion, and closed 1 competing proposal for the same section. Saved as a draft; publish a new version from Versions.",
        );

    let review = app.get(format!("/review/{alex}")).await;
    let review = review.assert_inertia();
    review.equals("review.decisions.0.outcome", "overtaken");
    review.equals("review.decisions.0.answer", "We contract with the holding company.");

    Ok(())
}

#[laravel::test]
async fn a_reviewer_can_say_they_wont_proceed_and_the_review_closes(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = publish_nda(&app, &[]).await?;
    let token = invite(&app, &started, "Morgan Lee", "morgan@globex.test", &mail).await;
    let first =
        json!([{ "section_id": "cover-party-1", "text": "Acme Holdings, Inc.", "reason": "Name." }]).to_string();
    app.post(format!("/review/{token}"))
        .json(json!({ "proposals": first }))
        .await
        .assert_session_has("status", "Sent: 1 proposed change.");

    app.post(format!("/review/{token}/declines"))
        .from(&format!("/review/{token}"))
        .form([("reason", "We went with another vendor.")])
        .await
        .assert_session_has(
            "status",
            format!("Sent: {} knows you won't proceed.", started.user.name),
        );

    let page = app
        .get(format!("/agreements/{}/review-invitations", started.id))
        .acting_as(&started.user)
        .await;
    let page = page.assert_inertia();
    page.equals("review.invitations.0.response", "We went with another vendor.");
    page.equals("review.invitations.0.ready_to_sign", false);
    assert!(
        app::domains::inbox::status::recent(&started.user, 10)
            .await?
            .iter()
            .any(|note| note.title == "Morgan Lee won't proceed with Globex NDA")
    );

    // (ai) Their open proposal is marked on Suggestions, so nobody accepts a change from a party that has left.
    let (_, clusters) = app::domains::suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    assert!(
        clusters[0]
            .comments
            .iter()
            .any(|comment| comment.body.contains("won't proceed"))
    );

    let review = app.get(format!("/review/{token}")).await;
    let review = review.assert_inertia();
    review.equals("review.declined_reason", "We went with another vendor.");
    review.has_count("review.sections", 0);
    // (ai) Closed: no more answers, and no second decline.
    let proposals = json!([{ "section_id": "cover-party-1", "text": "Globex, Inc.", "reason": "x" }]).to_string();
    app.post(format!("/review/{token}"))
        .json(json!({ "proposals": proposals }))
        .await
        .assert_invalid(&["proposals"]);
    app.post(format!("/review/{token}/declines"))
        .form([("reason", "")])
        .await
        .assert_invalid(&["reason"]);

    Ok(())
}

/// (ai) Publishes the next version with Party 1 renamed.
async fn republish(app: &Application, started: &Started, party: &str) -> laravel::Result<()> {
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
            "summary": "Renamed Party 1",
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

#[laravel::test]
async fn what_changed_counts_from_the_version_someone_last_opened(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = publish_nda(&app, &[]).await?;

    // (ai) A reviewer who opened 1.0 and never answered, then was sent 1.1.
    let token = invite(&app, &started, "Morgan Lee", "morgan@globex.test", &mail).await;
    app.get(format!("/review/{token}")).await.assert_ok();
    republish(&app, &started, "Acme Holdings, Inc.").await?;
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
        .form([("note", "")])
        .await
        .assert_redirect();
    let fresh = mail
        .queued::<app::domains::counterparty::mail::ReviewUpdateEmail>()
        .last()
        .unwrap()
        .mailable()
        .url
        .rsplit('/')
        .next()
        .unwrap()
        .to_string();
    app.get(format!("/review/{fresh}"))
        .await
        .assert_inertia()
        .equals("review.changes_since.since", "1.0")
        .has_count("review.changes_since.changes", 1);

    // (ai) A signer who opened the 1.1 request, then was sent 1.2 fresh.
    let sign = |app: &Application| {
        app.post(format!("/agreements/{}/signatures", started.id))
            .acting_as(&started.user)
            .form([
                ("signers[0][party]", "Party 2"),
                ("signers[0][name]", "Dana Cole"),
                ("signers[0][email]", "dana@client.test"),
            ])
    };
    sign(&app).await.assert_redirect();
    let first = mail.queued::<app::domains::signing::mail::SignatureRequestEmail>();
    let first = first
        .last()
        .unwrap()
        .mailable()
        .url
        .rsplit('/')
        .next()
        .unwrap()
        .to_string();
    app.get(format!("/sign/{first}")).await.assert_ok();
    republish(&app, &started, "Acme Group, Inc.").await?;
    // (ai) Withdraw the 1.1 request and send 1.2 fresh, as the lawyer did.
    let request = app
        .get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .prop("signing.requests.0.id")
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();
    app.delete(format!("/agreements/{}/signatures/{request}", started.id))
        .acting_as(&started.user)
        .await
        .assert_redirect();
    sign(&app).await.assert_redirect();
    let second = mail.queued::<app::domains::signing::mail::SignatureRequestEmail>();
    let second = second
        .last()
        .unwrap()
        .mailable()
        .url
        .rsplit('/')
        .next()
        .unwrap()
        .to_string();
    assert_ne!(first, second);
    app.get(format!("/sign/{second}"))
        .await
        .assert_inertia()
        .equals("signing.since_review.since", "1.1")
        .equals("signing.since_review.review_url", json!(null))
        .has_count("signing.since_review.changes", 1);

    Ok(())
}

#[laravel::test]
async fn a_replacing_change_is_redlined_against_the_section_it_replaces(app: Application) -> laravel::Result<()> {
    // (ai) Lawyer round 4, item 5: "1x → 2x Fees" was invisible because the whole replacement read as new text.
    let mail = mail::fake();
    let started = publish_nda(&app, &[]).await?;
    let token = invite(&app, &started, "Jordan Park", "jordan@globex.test", &mail).await;
    let view = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    let section = view
        .sections
        .iter()
        .find(|section| section.kind == BlockKind::Clause && section.text.contains("Confidential Information"))
        .unwrap();
    let edited = section
        .text
        .replacen("Confidential Information", "Protected Information", 1);
    let proposals =
        json!([{ "section_id": section.id, "effect": "replaces", "text": edited, "reason": "Our term." }]).to_string();
    app.post(format!("/review/{token}"))
        .json(json!({ "proposals": proposals }))
        .await
        .assert_session_has("status", "Sent: 1 proposed change.");

    let (_, clusters) = app::domains::suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    let words = &clusters[0].suggestions[0].words;
    let changed: Vec<(&str, app::domains::documents::diff::Change)> = words
        .iter()
        .filter(|word| word.change != app::domains::documents::diff::Change::Same)
        .map(|word| (word.text.as_str(), word.change))
        .collect();
    assert_eq!(
        changed,
        vec![
            ("Confidential", app::domains::documents::diff::Change::Removed),
            ("Protected", app::domains::documents::diff::Change::Added),
        ]
    );

    Ok(())
}
