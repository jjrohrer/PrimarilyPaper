use app::domains::documents::{self, DocumentKind};
use app::domains::teams;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn team_members_see_the_review_comparison_and_others_do_not(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let mut stranger = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Team", true).await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    let agreement = documents::ops::create(
        &owner,
        team.id,
        DocumentKind::Agreement,
        "Sample",
        app::seeders::sample_blocks(),
    )
    .await?;
    let url = format!("/agreements/{}/reviews", agreement.id);

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("domains/reviews/Compare")
        .equals("agreement.content_hash", agreement.content_hash.as_str())
        .equals("fingerprint.hash", agreement.content_hash.as_str());

    app.get(&url).acting_as(&stranger).await.assert_not_found();
    app.get(&url).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_agreements_home_lists_only_the_current_teams_agreements(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Team", true).await?;
    documents::ops::create(
        &owner,
        team.id,
        DocumentKind::Agreement,
        "Ours",
        app::seeders::sample_blocks(),
    )
    .await?;
    let other = teams::ops::create_team(&mut owner, "Other", false).await?;

    app.get("/agreements")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("domains/documents/Index")
        .has_count("agreements", 0)
        .equals("current_team.id", other.id.to_string());

    Ok(())
}

#[laravel::test]
async fn only_admins_see_the_design_language_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.get("/admin/ui")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("domains/design-language/Showcase")
        .has("fingerprint.randomart");
    app.get("/admin/ui").acting_as(&member).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn only_admins_see_the_block_editor_mockup(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.get("/admin/ui/editor")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("domains/design-language/EditorMockup")
        .equals("blocks.0.id", "title")
        .equals("blocks.3.children.1.children.0.id", "ai-permitted-retention");
    app.get("/admin/ui/editor").acting_as(&member).await.assert_forbidden();

    Ok(())
}
