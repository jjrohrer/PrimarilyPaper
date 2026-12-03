use app::domains::documents::blocks::{self, Block, Problem, Span};
use app::domains::documents::{self, DocumentKind};
use app::domains::teams;
use app::domains::versioning::VersionBump;
use app::models::User;
use laravel::testing::prelude::*;

fn tree(value: serde_json::Value) -> Vec<Block> {
    serde_json::from_value(value).unwrap()
}

fn tiny() -> Vec<Block> {
    tree(json!([
        { "id": "title", "kind": "title", "content": [{ "type": "text", "text": "Tiny" }] },
        { "id": "scope", "kind": "clause", "heading": "Scope", "content": [{ "type": "text", "text": "See " }, { "type": "ref", "target": "term" }, { "type": "text", "text": "." }] },
        { "id": "term", "kind": "clause", "heading": "Term", "content": [{ "type": "text", "text": "One year." }] }
    ]))
}

#[test]
fn clauses_get_standard_legal_numbers_at_every_depth() {
    let compiled = blocks::compile(&app::seeders::sample_blocks()).unwrap();
    let labels: Vec<(&str, Option<&str>)> = compiled
        .sections
        .iter()
        .map(|section| (section.id.as_str(), section.reference.as_deref()))
        .collect();

    assert!(labels.contains(&("definitions", Some("Section 1"))));
    assert!(labels.contains(&("ai-permitted", Some("Section 2.2"))));
    assert!(labels.contains(&("ai-permitted-output", Some("Section 2.2(b)"))));
    assert!(labels.contains(&("intro", None)));
}

#[test]
fn the_canonical_text_is_exactly_what_shasum_hashes() {
    let compiled = blocks::compile(&tiny()).unwrap();

    assert_eq!(
        compiled.canonical_text,
        "# Tiny\n\n1. Scope. See Section 2.\n\n2. Term. One year.\n"
    );
    assert_eq!(
        compiled.content_hash,
        "bcce5ee84b8d91d4ca82ef592078b300f3b61f740fc11a15db2e1fe9913b1dbf"
    );
}

#[test]
fn moving_a_clause_renumbers_every_reference_to_it() {
    let mut moved = tiny();
    let term = moved.remove(2);
    moved.insert(1, term);

    let compiled = blocks::compile(&moved).unwrap();

    assert!(compiled.canonical_text.contains("2. Scope. See Section 1."));
}

#[test]
fn a_reference_to_a_missing_or_unnumbered_block_is_refused() {
    let broken = tree(json!([
        { "id": "intro", "kind": "paragraph", "content": [{ "type": "text", "text": "Preamble." }] },
        { "id": "a", "kind": "clause", "content": [{ "type": "ref", "target": "gone" }] },
        { "id": "b", "kind": "clause", "content": [{ "type": "ref", "target": "intro" }] },
        { "id": "a", "kind": "clause", "content": [] }
    ]));

    let problems = blocks::compile(&broken).unwrap_err().0;

    assert!(problems.contains(&Problem::MissingTarget {
        from: "a".into(),
        target: "gone".into()
    }));
    assert!(problems.contains(&Problem::UnnumberedTarget {
        from: "b".into(),
        target: "intro".into()
    }));
    assert!(problems.contains(&Problem::DuplicateId("a".into())));
}

#[laravel::test]
async fn a_revision_is_saved_as_the_next_version_with_its_own_hash(_app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Owner's team", true).await?;
    let first = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Tiny", tiny()).await?;

    let mut edited = tiny();
    edited[2].content = vec![Span::Text {
        text: "Two years.".into(),
    }];
    let second = documents::ops::revise(team.id, first.id, VersionBump::Build, edited)
        .await?
        .unwrap();

    assert_eq!(first.version, "0.1.0");
    assert_eq!(second.version, "0.1.1");
    assert_ne!(first.content_hash, second.content_hash);

    Ok(())
}

#[laravel::test]
async fn another_team_cannot_read_or_revise_a_document(_app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let mut stranger = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Owner's team", true).await?;
    let other_team = teams::ops::create_team(&mut stranger, "Stranger's team", true).await?;
    let document = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Tiny", tiny()).await?;

    assert!(
        documents::status::current_in_team(other_team.id, document.id)
            .await?
            .is_none()
    );
    assert!(
        documents::ops::revise(other_team.id, document.id, VersionBump::Build, tiny())
            .await?
            .is_none()
    );

    Ok(())
}

#[test]
fn a_heading_must_have_words_and_no_full_stop_of_its_own() {
    let broken = tree(json!([
        { "id": "a", "kind": "clause", "heading": "  ", "content": [{ "type": "text", "text": "Text." }] },
        { "id": "b", "kind": "clause", "heading": "Notices.", "content": [] },
        { "id": "c", "kind": "clause", "heading": "Notices", "content": [] }
    ]));

    let problems = blocks::compile(&broken).unwrap_err().0;

    // (ai) The compiler prints "1. Heading." itself, so a blank heading would print "1. ." and a full stop "2. Notices..".
    assert_eq!(
        problems,
        vec![Problem::BadHeading("a".into()), Problem::BadHeading("b".into())]
    );
}
