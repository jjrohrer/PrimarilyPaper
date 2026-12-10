use app::domains::documents::blocks::{Block, Span};
use app::domains::documents::changes::ChangeKind;
use app::domains::documents::edits::{self, Edit, Placement};
use app::domains::documents::{self, DocumentKind, DocumentViewDto};
use app::domains::teams;
use app::domains::versioning::{PublishBump, PublishRefusal, VersionBump};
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

fn reword(blocks: &[Block], section: &str, text: &str) -> Vec<Block> {
    let edit = Edit::Reword {
        section_id: section.to_string(),
        content: vec![Span::Text { text: text.to_string() }],
        heading: None,
    };
    edits::apply(blocks, &edit).expect("(ai) valid edit")
}

async fn draft(team_id: Uuid, id: Uuid, blocks: Vec<Block>) -> laravel::Result<()> {
    documents::ops::revise(team_id, id, VersionBump::Build, blocks)
        .await?
        .unwrap();
    Ok(())
}

#[laravel::test]
async fn many_drafts_publish_as_one_version_showing_only_the_net_change(_app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let id = agreement.id;
    let first = documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    assert_eq!(first.number, "1.0");

    // (ai) Twenty working drafts: rewordings, a revert, a detour through another section, then one word changed.
    let base = app::seeders::sample_blocks();
    for round in 0..18 {
        draft(
            team_id,
            id,
            reword(&base, "term", &format!("Draft wording number {round}.")),
        )
        .await?;
    }
    draft(
        team_id,
        id,
        reword(&base, "def-purpose", "\"Purpose\" means anything at all."),
    )
    .await?;
    let original = "The obligations in Section 2 survive for three years after the MNDA Term ends.";
    let settled = reword(&base, "term", &original.replace("three", "two"));
    let settled = edits::apply(
        &settled,
        &Edit::Reword {
            section_id: "term".to_string(),
            content: vec![
                Span::Text {
                    text: "The obligations in ".to_string(),
                },
                Span::Ref {
                    target: "ai-use".to_string(),
                },
                Span::Text {
                    text: " survive for two years after the MNDA Term ends.".to_string(),
                },
            ],
            heading: None,
        },
    )
    .unwrap();
    draft(team_id, id, settled).await?;

    let second = documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();

    assert_eq!(second.number, "1.1");
    assert_eq!(second.collapsed_count, 20);
    assert_eq!(second.collapses_from.as_deref(), Some("1.0.1"));
    assert_eq!(second.collapses_to.as_deref(), Some("1.0.20"));
    assert_eq!(second.changes.len(), 1, "{:?}", second.changes);
    assert_eq!(second.changes[0].kind, ChangeKind::Reworded);
    assert_eq!(second.changes[0].after.as_deref(), Some("Section 4"));

    Ok(())
}

#[laravel::test]
async fn drafts_that_add_up_to_no_change_publish_nothing(_app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let id = agreement.id;
    documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();

    let again = documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap();
    assert_eq!(
        again.map(|published| published.number),
        Err(PublishRefusal::NoDrafts("1.0".to_string()))
    );

    let base = app::seeders::sample_blocks();
    draft(team_id, id, reword(&base, "term", "Something else entirely.")).await?;
    draft(team_id, id, base).await?;
    let reverted = documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap();
    assert_eq!(
        reverted.map(|published| published.number),
        Err(PublishRefusal::NoNetChange("1.0".to_string()))
    );

    Ok(())
}

#[laravel::test]
async fn a_major_publish_starts_the_next_major_and_drafts_continue_from_it(_app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let id = agreement.id;
    documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    let base = app::seeders::sample_blocks();
    draft(team_id, id, reword(&base, "term", "Changed.")).await?;

    let major = documents::ops::publish(team_id, id, PublishBump::Major, &owner)
        .await?
        .unwrap()
        .unwrap();
    assert_eq!(major.number, "2.0");

    draft(team_id, id, reword(&base, "term", "Changed again.")).await?;
    let latest = documents::status::current_in_team(team_id, id).await?.unwrap();
    assert_eq!(latest.version, "2.0.1");

    Ok(())
}

#[laravel::test]
async fn a_moved_section_is_one_move_not_a_renumbering_of_its_neighbours(_app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let id = agreement.id;
    documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();

    let moved = edits::apply(
        &app::seeders::sample_blocks(),
        &Edit::Move {
            section_id: "term".to_string(),
            placement: Placement::Before("definitions".to_string()),
        },
    )
    .unwrap();
    draft(team_id, id, moved).await?;
    let published = documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();

    let kinds: Vec<(ChangeKind, Option<String>, Option<String>)> = published
        .changes
        .iter()
        .map(|change| (change.kind, change.before.clone(), change.after.clone()))
        .collect();
    assert_eq!(
        kinds,
        [(
            ChangeKind::Moved,
            Some("Section 4".to_string()),
            Some("Section 1".to_string())
        )]
    );

    Ok(())
}

#[laravel::test]
async fn members_publish_from_the_versions_page_and_strangers_cannot(app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id: _,
        agreement,
    } = setup().await?;
    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    let url = format!("/agreements/{}/versions", agreement.id);

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("domains/documents/Versions")
        .equals("publications.pending.drafts", 1)
        .has_count("publications.published", 0);
    app.get(&url).acting_as(&stranger).await.assert_not_found();
    app.post(&url)
        .acting_as(&stranger)
        .json(json!({ "bump": "minor" }))
        .await
        .assert_not_found();

    app.post(&url)
        .acting_as(&owner)
        .json(json!({ "bump": "minor" }))
        .await
        .assert_redirect();

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publications.published.0.number", "1.0")
        .equals("publications.published.0.published_by", owner.name.as_str())
        .equals("publications.pending", serde_json::Value::Null);
    app.get("/agreements")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("agreements.0.published", "1.0");

    Ok(())
}

#[laravel::test]
async fn the_versions_page_rolls_the_agreement_back_to_a_published_version(app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let id = agreement.id;
    let first = documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    draft(
        team_id,
        id,
        reword(&app::seeders::sample_blocks(), "term", "Five years."),
    )
    .await?;
    let second = documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    let url = format!("/agreements/{id}/versions");

    let page = app.get(&url).acting_as(&owner).await;
    page.assert_inertia()
        .equals("publications.published.0.number", "1.1")
        .equals("publications.current_content_hash", second.content_hash.as_str())
        .equals(
            "publications.published.1.version_id",
            first.version_id.to_string().as_str(),
        );
    let base = page
        .assert_inertia()
        .prop("publications.current_version_id")
        .and_then(|value| value.as_str())
        .map(String::from)
        .unwrap();

    app.post(format!("/agreements/{id}/restores"))
        .acting_as(&owner)
        .json(json!({ "base_version_id": base, "from_version_id": first.version_id }))
        .await
        .assert_redirect();

    // (ai) 1.0's text is back as a new draft, waiting to be published; 1.1 stays in the history.
    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publications.current_content_hash", first.content_hash.as_str())
        .equals("publications.pending.drafts", 1)
        .has_count("publications.published", 2);

    Ok(())
}

#[laravel::test]
async fn a_published_version_carries_its_note_but_not_in_its_text(app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let id = agreement.id;
    let first = documents::ops::publish(team_id, id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    let base = app::seeders::sample_blocks();

    draft(team_id, id, reword(&base, "term", "Two years.")).await?;
    app.post(format!("/agreements/{id}/versions"))
        .acting_as(&owner)
        .form([("bump", "minor"), ("note", "  Shorter term, as Globex asked.  ")])
        .await
        .assert_redirect();
    draft(team_id, id, reword(&base, "term", "Eighteen months.")).await?;
    let third = documents::ops::publish_with_note(team_id, id, PublishBump::Minor, &owner, None)
        .await?
        .unwrap()
        .unwrap();
    draft(team_id, id, reword(&base, "term", "One year.")).await?;
    let fourth = documents::ops::publish_with_note(
        team_id,
        id,
        PublishBump::Minor,
        &owner,
        Some("Settled on one year.".into()),
    )
    .await?
    .unwrap()
    .unwrap();

    app.get(format!("/agreements/{id}/versions"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publications.published.0.note", "Settled on one year.")
        .equals("publications.published.1.note", serde_json::Value::Null)
        .equals("publications.published.2.note", "Shorter term, as Globex asked.");

    // (ai) Someone who last saw 1.0 and now sees 1.3 gets every note in between, oldest first; 1.0's own is not news.
    let notes = documents::status::version_notes_between(id, first.version_id, fourth.version_id).await?;
    let said: Vec<_> = notes
        .iter()
        .map(|each| (each.version.as_str(), each.note.as_str()))
        .collect();
    assert_eq!(
        said,
        vec![
            ("1.1", "Shorter term, as Globex asked."),
            ("1.3", "Settled on one year.")
        ]
    );
    assert!(
        documents::status::version_notes_between(id, third.version_id, third.version_id)
            .await?
            .is_empty()
    );

    // (ai) The note is not part of what is hashed and signed.
    assert!(!fourth.content_hash.is_empty());
    let text = documents::status::view_at(id, fourth.version_id)
        .await?
        .unwrap()
        .canonical_text;
    assert!(!text.contains("Settled on one year."));

    Ok(())
}
