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
    let _ = started.team;

    Ok(())
}
