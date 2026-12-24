//! (ai) Several people (or tabs) editing one agreement: edits to different sections combine, edits to the same one
//! are refused, and each open editor hears who else is there and what they saved.

use app::domains::documents::blocks::{Block, BlockKind, Span};
use app::domains::documents::merge::merge;
use app::domains::documents::{self, DocumentKind};
use app::domains::teams;
use app::models::User;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

fn clause(id: &str, text: &str, children: Vec<Block>) -> Block {
    Block {
        id: id.to_string(),
        kind: BlockKind::Clause,
        heading: None,
        content: vec![Span::Text { text: text.to_string() }],
        children,
        amends: None,
    }
}

fn agreement() -> Vec<Block> {
    vec![
        clause(
            "a",
            "Fees.",
            vec![clause("a1", "Monthly.", vec![]), clause("a2", "Late.", vec![])],
        ),
        clause("b", "Term.", vec![]),
        clause("c", "Law.", vec![]),
    ]
}

fn outline(blocks: &[Block]) -> String {
    blocks
        .iter()
        .map(|block| {
            let Some(Span::Text { text }) = block.content.first() else {
                return block.id.clone();
            };
            format!("{}:{text}[{}]", block.id, outline(&block.children))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn edits_to_different_sections_combine() {
    let base = agreement();
    let mut mine = base.clone();
    mine[0].children[0] = clause("a1", "Weekly.", vec![]);
    mine.push(clause("mine", "Added here.", vec![]));
    // (ai) Theirs: rewords the parent, moves nothing, deletes a2, adds after b.
    let mut theirs = base.clone();
    theirs[0].content = vec![Span::Text {
        text: "Fees and costs.".to_string(),
    }];
    theirs[0].children.pop();
    theirs.insert(2, clause("theirs", "Added there.", vec![]));

    let merged = merge(&base, &mine, &theirs).unwrap();
    assert_eq!(
        outline(&merged),
        "a:Fees and costs.[a1:Weekly.[]] b:Term.[] theirs:Added there.[] c:Law.[] mine:Added here.[]"
    );
}

#[test]
fn a_section_edited_here_and_moved_there_keeps_both() {
    let base = agreement();
    let mut mine = base.clone();
    mine[1] = clause("b", "Two years.", vec![]);
    let mut theirs = base.clone();
    theirs.swap(1, 2);

    assert_eq!(
        outline(&merge(&base, &mine, &theirs).unwrap()),
        "a:Fees.[a1:Monthly.[] a2:Late.[]] c:Law.[] b:Two years.[]"
    );
}

#[test]
fn anything_decided_differently_is_not_combined() {
    let base = agreement();
    let mut reworded = base.clone();
    reworded[1] = clause("b", "One year.", vec![]);
    let mut otherwise = base.clone();
    otherwise[1] = clause("b", "Two years.", vec![]);
    let mut deleted = base.clone();
    deleted.remove(1);
    assert!(merge(&base, &reworded, &otherwise).is_none());
    assert!(merge(&base, &reworded, &deleted).is_none());
    assert!(merge(&base, &deleted, &reworded).is_none());

    // (ai) Added inside a section the other side deleted.
    let mut added = base.clone();
    added[1].children.push(clause("b1", "Renewal.", vec![]));
    assert!(merge(&base, &added, &deleted).is_none());

    // (ai) Moved to two different places.
    let mut under_a = deleted.clone();
    under_a[0].children.push(base[1].clone());
    let mut under_c = deleted.clone();
    under_c[1].children.push(base[1].clone());
    assert!(merge(&base, &under_a, &under_c).is_none());

    // (ai) Each moved under the other, which would drop both from the tree.
    let mut c_in_b = deleted.clone();
    c_in_b.remove(1);
    c_in_b.push(Block {
        children: vec![base[2].clone()],
        ..base[1].clone()
    });
    assert!(merge(&base, &under_c, &c_in_b).is_none());

    // (ai) A reference to a section the other side deleted.
    let mut refers = base.clone();
    refers[2].content = vec![Span::Ref {
        target: "b".to_string(),
    }];
    assert!(merge(&base, &refers, &deleted).is_none());
}

struct Setup {
    owner: User,
    mate: User,
    id: Uuid,
    version: Uuid,
}

async fn setup() -> laravel::Result<Setup> {
    let mut owner = User::factory().create().await?;
    let mut mate = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Shared", false).await?;
    teams::ops::create_team(&mut mate, "Theirs", true).await?;
    teams::ops::invite(team.id, &owner, &mate.email, teams::TeamRole::Member).await?;
    let created = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Together", agreement()).await?;

    Ok(Setup {
        owner,
        mate,
        id: created.id,
        version: created.version_id,
    })
}

async fn latest_blocks(id: Uuid) -> laravel::Result<Vec<Block>> {
    let team = documents::status::team_of_document(id).await?.unwrap();
    Ok(documents::status::editor(team, id).await?.unwrap().blocks)
}

fn draft(base: Uuid, blocks: &[Block]) -> serde_json::Value {
    json!({ "base_version_id": base, "blocks": serde_json::to_string(blocks).unwrap(), "summary": "Edited" })
}

#[laravel::test]
async fn two_people_saving_from_the_same_version_both_keep_their_edits(app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        mate,
        id,
        version,
    } = setup().await?;
    let url = format!("/agreements/{id}/drafts");
    let mut first = agreement();
    first[1] = clause("b", "Two years.", vec![]);
    app.post(&url)
        .acting_as(&mate)
        .json(draft(version, &first))
        .await
        .assert_redirect();
    let mut second = agreement();
    second[2] = clause("c", "Texas law.", vec![]);
    app.post(&url)
        .acting_as(&owner)
        .json(draft(version, &second))
        .await
        .assert_redirect();

    let latest = latest_blocks(id).await?;
    assert_eq!(latest[1], first[1]);
    assert_eq!(latest[2], second[2]);

    // (ai) The owner's tab still shows only its own text; it says so, and its next edit to c still goes through.
    let team = documents::status::team_of_document(id).await?.unwrap();
    let current = documents::status::current_in_team(team, id).await?.unwrap();
    let mut third = second.clone();
    third[2] = clause("c", "Ohio law.", vec![]);
    let mut form = draft(current.version_id, &third);
    form["ancestor"] = json!(serde_json::to_string(&second).unwrap());
    app.post(&url).acting_as(&owner).json(form).await.assert_redirect();
    let latest = latest_blocks(id).await?;
    assert_eq!(latest[1], first[1], "the other person's edit is still there");
    assert_eq!(latest[2], third[2]);

    Ok(())
}

#[laravel::test]
async fn an_open_editor_hears_who_else_is_there_and_what_they_saved(app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        mate,
        id,
        version,
    } = setup().await?;
    let tab = |tab: Uuid| format!("/agreements/{id}/presence/{tab}");
    let (mine, theirs) = (Uuid::nil(), Uuid::max());

    app.put(tab(mine))
        .acting_as(&owner)
        .json(json!({ "base_version_id": version }))
        .await
        .assert_ok()
        .assert_json_path("people", json!([]))
        .assert_json_path("elsewhere", json!(null));
    app.put(tab(theirs))
        .acting_as(&mate)
        .json(json!({ "base_version_id": version, "block_id": "b" }))
        .await
        .assert_ok()
        .assert_json_path("people.0.name", owner.name.as_str())
        .assert_json_path("people.0.you", false);

    let mut edited = agreement();
    edited[1] = clause("b", "Two years.", vec![]);
    app.post(format!("/agreements/{id}/drafts"))
        .acting_as(&mate)
        .json(draft(version, &edited))
        .await
        .assert_redirect();
    app.put(tab(mine))
        .acting_as(&owner)
        .json(json!({ "base_version_id": version }))
        .await
        .assert_ok()
        .assert_json_path("people.0.block_id", "b")
        .assert_json_path("elsewhere.names", json!([mate.name]))
        .assert_json_path("elsewhere.you", false)
        .assert_json_path("elsewhere.same", false)
        .assert_json_path("elsewhere.changes.0.section_id", "b");

    app.delete(tab(theirs)).acting_as(&mate).await.assert_no_content();
    app.put(tab(mine))
        .acting_as(&owner)
        .json(json!({ "base_version_id": version }))
        .await
        .assert_json_path("people", json!([]));

    let stranger = User::factory().create().await?;
    app.put(tab(mine))
        .acting_as(&stranger)
        .json(json!({ "base_version_id": version }))
        .await
        .assert_not_found();

    Ok(())
}
