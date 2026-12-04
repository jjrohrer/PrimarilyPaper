use app::domains::documents::blocks::{Block, Span};
use app::domains::documents::edits::{self, Edit};
use app::domains::documents::{self, DocumentKind, DocumentViewDto, EditRefusal};
use app::domains::teams;
use app::models::User;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

struct Setup {
    owner: User,
    team_id: Uuid,
    agreement: DocumentViewDto,
}

async fn setup() -> laravel::Result<Setup> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Team", true).await?;
    let agreement = documents::ops::create(
        &owner,
        team.id,
        DocumentKind::Agreement,
        "Sample",
        app::seeders::sample_blocks(),
    )
    .await?;

    Ok(Setup {
        owner,
        team_id: team.id,
        agreement,
    })
}

fn reworded(text: &str) -> Vec<Block> {
    let edit = Edit::Reword {
        section_id: "term".to_string(),
        content: vec![Span::Text { text: text.to_string() }],
        heading: None,
    };
    edits::apply(&app::seeders::sample_blocks(), &edit).unwrap()
}

#[laravel::test]
async fn an_edit_is_saved_as_a_draft_with_its_author_and_summary(_app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;

    let saved = documents::ops::save_edit(
        team_id,
        agreement.id,
        &owner,
        agreement.version_id,
        reworded("Two years."),
        "Edited Section 4",
    )
    .await?
    .unwrap()
    .unwrap();
    assert_eq!(saved.version, "0.1.1");

    let history = documents::status::section_history(team_id, agreement.id, "term")
        .await?
        .unwrap();
    assert_eq!(history[0].number, "0.1.1");
    assert_eq!(history[0].author.as_deref(), Some(owner.name.as_str()));
    assert_eq!(history[0].summary.as_deref(), Some("Edited Section 4"));
    assert!(history[0].words.iter().any(|word| word.text.contains("Two")));
    assert_eq!(
        history.last().map(|first| first.summary.as_deref()),
        Some(Some("Created"))
    );

    let untouched = documents::status::section_history(team_id, agreement.id, "def-purpose")
        .await?
        .unwrap();
    assert_eq!(untouched.len(), 1, "only the version that created it");

    Ok(())
}

#[laravel::test]
async fn stale_and_invalid_saves_are_refused(_app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let id = agreement.id;
    documents::ops::save_edit(team_id, id, &owner, agreement.version_id, reworded("First."), "One")
        .await?
        .unwrap()
        .unwrap();

    let stale = documents::ops::save_edit(team_id, id, &owner, agreement.version_id, reworded("Second."), "Two")
        .await?
        .unwrap();
    assert_eq!(
        stale.map(|view| view.version),
        Err(EditRefusal::Stale("0.1.1".to_string()))
    );

    let current = documents::status::current_in_team(team_id, id).await?.unwrap();
    let mut broken = app::seeders::sample_blocks();
    broken[3].content = vec![Span::Ref {
        target: "no-such-section".to_string(),
    }];
    let invalid = documents::ops::save_edit(team_id, id, &owner, current.version_id, broken, "Break it")
        .await?
        .unwrap();
    assert!(matches!(invalid, Err(EditRefusal::Invalid(_))));
    assert_eq!(
        documents::status::current_in_team(team_id, id).await?.unwrap().version,
        "0.1.1"
    );

    Ok(())
}

#[laravel::test]
async fn restoring_an_earlier_version_adds_a_draft_and_keeps_the_ones_between(
    _app: Application,
) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let id = agreement.id;
    let edited = documents::ops::save_edit(team_id, id, &owner, agreement.version_id, reworded("Changed."), "Edit")
        .await?
        .unwrap()
        .unwrap();

    let restored = documents::ops::restore(team_id, id, &owner, edited.version_id, agreement.version_id)
        .await?
        .unwrap()
        .unwrap();

    assert_eq!(restored.version, "0.1.2");
    assert_eq!(restored.content_hash, agreement.content_hash);
    let history = documents::status::section_history(team_id, id, "term").await?.unwrap();
    let numbers: Vec<&str> = history.iter().map(|revision| revision.number.as_str()).collect();
    assert_eq!(numbers, ["0.1.2", "0.1.1", "0.1.0"]);
    assert_eq!(history[0].summary.as_deref(), Some("Restored version 0.1.0"));

    Ok(())
}

#[laravel::test]
async fn members_edit_through_the_pages_and_strangers_cannot(app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id: _,
        agreement,
    } = setup().await?;
    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    let url = format!("/agreements/{}/edit", agreement.id);

    let page = app.get(&url).acting_as(&owner).await.assert_ok().assert_inertia();
    page.component("domains/documents/Edit")
        .equals("editor.version_id", agreement.version_id.to_string())
        .equals("editor.blocks.0.id", "title");
    page.missing("history");
    app.get(&url).acting_as(&stranger).await.assert_not_found();

    let save = json!({
        "base_version_id": agreement.version_id,
        "blocks": serde_json::to_string(&reworded("Through the page.")).unwrap(),
        "summary": "Edited Section 4",
    });
    let drafts = format!("/agreements/{}/drafts", agreement.id);
    app.post(&drafts)
        .acting_as(&stranger)
        .json(save.clone())
        .await
        .assert_not_found();
    app.post(&drafts).acting_as(&owner).json(save).await.assert_redirect();

    app.get(format!("{url}?section=term"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("editor.version", "0.1.1")
        .reload_only(&["history"])
        .await
        .equals("history.0.summary", "Edited Section 4");

    Ok(())
}

#[laravel::test]
async fn an_added_clause_has_its_own_history_and_does_not_move_the_ones_it_renumbers(
    _app: Application,
) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let mut blocks = app::seeders::sample_blocks();
    let added = Block {
        id: "clause-new".to_string(),
        kind: app::domains::documents::blocks::BlockKind::Clause,
        heading: None,
        content: vec![Span::Text {
            text: "Each party may use AI tools of its own choosing.".to_string(),
        }],
        children: Vec::new(),
        amends: None,
    };
    // (ai) Before "Use of AI Tools", so it and every section after it renumber.
    blocks.insert(3, added);

    documents::ops::save_edit(
        team_id,
        agreement.id,
        &owner,
        agreement.version_id,
        blocks,
        "Added Section 2",
    )
    .await?
    .unwrap()
    .unwrap();

    let history = documents::status::section_history(team_id, agreement.id, "clause-new")
        .await?
        .unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].summary.as_deref(), Some("Added Section 2"));
    assert_eq!(history[0].reference.as_deref(), Some("Section 2"));
    for shifted in ["ai-use", "confidentiality", "term"] {
        let revisions = documents::status::section_history(team_id, agreement.id, shifted)
            .await?
            .unwrap();
        assert_eq!(revisions.len(), 1, "{shifted} was only renumbered, not moved");
    }

    Ok(())
}
