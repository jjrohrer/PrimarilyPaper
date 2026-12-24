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
