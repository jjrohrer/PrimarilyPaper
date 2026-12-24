use app::domains::documents::blocks::{Block, BlockKind};
use app::domains::documents::{self, DocumentKind};
use app::domains::{engagements, teams};
use app::models::User;
use laravel::testing::prelude::*;

// (ai) Engagements group a team's agreements by client, employee or contractor (JJ, 2026-12-24).

fn title() -> Vec<Block> {
    vec![Block {
        id: "title".into(),
        kind: BlockKind::Title,
        heading: None,
        content: Vec::new(),
        children: Vec::new(),
        amends: None,
    }]
}

#[laravel::test]
async fn agreements_are_filed_under_an_engagement_and_out_again(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let agreement = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Acme SOW", title()).await?;

    app.post("/engagements")
        .acting_as(&owner)
        .form([("name", "Acme Corp")])
        .await
        .assert_redirect();
    let acme = engagements::status::list_for_team(team.id).await?.remove(0);
    app.get("/agreements")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("engagements.0.name", "Acme Corp");

    app.put(format!("/agreements/{}/engagement", agreement.id))
        .acting_as(&owner)
        .form([("engagement", acme.id.to_string())])
        .await
        .assert_redirect();
    assert_eq!(
        documents::status::list_for_team(team.id).await?[0].engagement_id,
        Some(acme.id)
    );

    app.put(format!("/engagements/{}", acme.id))
        .acting_as(&owner)
        .form([("name", "Acme Corporation")])
        .await
        .assert_redirect();
    assert_eq!(
        engagements::status::in_team(team.id, acme.id).await?.unwrap().name,
        "Acme Corporation"
    );

    app.put(format!("/agreements/{}/engagement", agreement.id))
        .acting_as(&owner)
        .form([("engagement", "")])
        .await
        .assert_redirect();
    assert_eq!(documents::status::list_for_team(team.id).await?[0].engagement_id, None);

    Ok(())
}

#[laravel::test]
async fn another_teams_engagement_cant_be_used(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let agreement = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Acme SOW", title()).await?;
    let mut other = User::factory().create().await?;
    let elsewhere = teams::ops::create_team(&mut other, "Elsewhere", true).await?;
    let theirs = engagements::ops::create(elsewhere.id, "Their client").await?;

    app.put(format!("/agreements/{}/engagement", agreement.id))
        .acting_as(&owner)
        .form([("engagement", theirs.id.to_string())])
        .await
        .assert_invalid(&["engagement"]);
    app.put(format!("/engagements/{}", theirs.id))
        .acting_as(&owner)
        .form([("name", "Mine now")])
        .await
        .assert_not_found();
    app.put(format!("/agreements/{}/engagement", agreement.id))
        .acting_as(&owner)
        .form([("engagement", "new"), ("new_engagement", "")])
        .await
        .assert_invalid(&["new_engagement"]);

    Ok(())
}

// (ai) JJ, 2026-12-24: after importing into an engagement, the next import still belongs there. Opening an engagement or
// one of its agreements enters it; it lasts until all agreements are opened.
#[laravel::test]
async fn an_engagement_stays_until_you_leave_it(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let nursehub = engagements::ops::create(team.id, "NurseHub").await?;
    let filed = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "SOW", title()).await?;
    documents::ops::set_engagement(team.id, filed.id, Some(nursehub.id)).await?;
    let loose = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Lease", title()).await?;

    let opened = app.get(format!("/engagements/{}", nursehub.id)).acting_as(&owner).await;
    opened
        .assert_inertia()
        .component("domains/engagements/Show")
        .equals("agreements.0.title", "SOW")
        .missing("agreements.1")
        .equals("workspace.engagement.name", "NurseHub");
    app.get("/templates")
        .acting_as(&owner)
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("workspace.engagement.name", "NurseHub");

    // (ai) A new agreement started from there is filed there.
    app.post("/templates/blank/agreements")
        .acting_as(&owner)
        .form([("name", "New SOW"), ("engagement", &nursehub.id.to_string())])
        .await
        .assert_redirect();
    let agreements = documents::status::list_for_team(team.id).await?;
    let started = agreements.iter().find(|each| each.title == "New SOW").unwrap();
    assert_eq!(started.engagement_id, Some(nursehub.id));

    // (ai) An agreement in none says so, and all agreements leaves the engagement.
    app.get(format!("/agreements/{}/edit", filed.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("workspace.engagement.name", "NurseHub");
    app.get(format!("/agreements/{}/versions", loose.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("workspace.engagement", serde_json::Value::Null);
    let left = app
        .get("/agreements")
        .acting_as(&owner)
        .with_cookies_from(&opened)
        .await;
    app.get("/templates")
        .acting_as(&owner)
        .with_cookies_from(&left)
        .await
        .assert_inertia()
        .equals("workspace", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn an_engagement_is_only_shown_to_its_team(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    teams::ops::create_team(&mut owner, "Studio", true).await?;
    let mut other = User::factory().create().await?;
    let elsewhere = teams::ops::create_team(&mut other, "Elsewhere", true).await?;
    let theirs = engagements::ops::create(elsewhere.id, "Their client").await?;

    app.get(format!("/engagements/{}", theirs.id))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.post("/templates/blank/agreements")
        .acting_as(&owner)
        .form([("name", "Mine"), ("engagement", &theirs.id.to_string())])
        .await
        .assert_invalid(&["engagement"]);

    Ok(())
}
