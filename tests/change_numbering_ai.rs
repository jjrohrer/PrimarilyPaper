//! (ai) Removing a published Change keeps its number: it reads "Change 1. [Deleted]" and the Changes after it keep
//! theirs (JJ, 2026-12-12). A Change that was never published just goes, and the ones after it renumber.

use app::domains::documents;
use app::domains::documents::blocks::{self, Amendment, Block, BlockKind, Effect, Span};
use app::domains::teams;
use app::models::User;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

fn change(id: &str, target: &str, text: &str) -> Block {
    Block {
        id: id.into(),
        kind: BlockKind::Change,
        heading: None,
        content: vec![Span::Text { text: text.into() }],
        children: vec![],
        amends: Some(Amendment {
            target: target.into(),
            effect: Effect::Replaces,
        }),
    }
}

async fn save(app: &Application, user: &User, team: Uuid, id: Uuid, edit: impl FnOnce(&mut Vec<Block>)) -> String {
    let view = documents::status::current_in_team(team, id).await.unwrap().unwrap();
    let mut tree: Vec<Block> = documents::status::blocks_at(view.version_id).await.unwrap().unwrap();
    edit(&mut tree);
    app.post(format!("/agreements/{id}/drafts"))
        .acting_as(user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(&tree).unwrap(),
            "summary": "Edited the Changes",
        }))
        .await
        .assert_redirect();
    let now = documents::status::current_in_team(team, id).await.unwrap().unwrap();
    let tree: Vec<Block> = documents::status::blocks_at(now.version_id).await.unwrap().unwrap();
    blocks::compile(&tree).unwrap().canonical_text
}

#[laravel::test]
async fn a_removed_published_change_keeps_its_number(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?.id;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Globex NDA")])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team).await?[0].id;
    let clauses: Vec<String> = documents::status::current_in_team(team, id)
        .await?
        .unwrap()
        .sections
        .iter()
        .filter(|section| section.kind == BlockKind::Clause && section.depth == 1)
        .map(|section| section.id.clone())
        .collect();

    save(&app, &user, team, id, |tree| {
        tree.push(change("change-a", &clauses[0], "First."));
        tree.push(change("change-b", &clauses[1], "Second."));
    })
    .await;
    app.post(format!("/agreements/{id}/versions"))
        .acting_as(&user)
        .form([("bump", "minor")])
        .await
        .assert_redirect();
    app.get(format!("/agreements/{id}/edit"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("editor.published_changes", json!(["change-a", "change-b"]));

    // (ai) A draft-only Change added after publishing renumbers freely when removed.
    let text = save(&app, &user, team, id, |tree| {
        tree.push(change("change-c", &clauses[2], "Third."));
    })
    .await;
    assert!(text.contains("Change 3 (replaces"));

    // (ai) Dropping the published first Change (as an older client or another path might) leaves its number held.
    let text = save(&app, &user, team, id, |tree| {
        tree.retain(|block| block.id != "change-a" && block.id != "change-c");
    })
    .await;
    assert!(text.contains("Change 1. [Deleted]"), "{text}");
    assert!(text.contains("Change 2 (replaces"), "{text}");
    assert!(!text.contains("First."));
    assert!(!text.contains("Change 3"));

    // (ai) The deleted Change can't be removed again: it stays as long as a published version has it.
    let text = save(&app, &user, team, id, |tree| {
        tree.retain(|block| block.id != "change-a");
    })
    .await;
    assert!(text.contains("Change 1. [Deleted]"), "{text}");

    Ok(())
}
