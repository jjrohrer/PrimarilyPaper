//! (ai) Comparisons between versions must show a Change's words, not just its heading: a clause added between
//! versions is the biggest change a version can make, and a reviewer who trusts the comparison must see all of it.

use app::domains::documents::blocks::{Amendment, Block, BlockKind, Effect, Span};
use app::domains::documents::changes::{self, ChangeKind, NetChangeDto};
use app::domains::documents::diff::Change;

fn text(value: &str) -> Vec<Span> {
    vec![Span::Text {
        text: value.to_string(),
    }]
}

fn clause(id: &str, heading: &str, body: &str) -> Block {
    Block {
        id: id.to_string(),
        kind: BlockKind::Clause,
        heading: Some(heading.to_string()),
        content: text(body),
        children: Vec::new(),
        amends: None,
    }
}

fn change(id: &str, target: &str, effect: Effect, body: &str) -> Block {
    Block {
        id: id.to_string(),
        kind: BlockKind::Change,
        heading: None,
        content: text(body),
        children: Vec::new(),
        amends: Some(Amendment {
            target: target.to_string(),
            effect,
        }),
    }
}

fn standard() -> Vec<Block> {
    vec![
        clause("s1", "Confidentiality", "Keep it secret."),
        clause("s2", "Liability", "Capped at fees paid."),
    ]
}

fn with(extra: Vec<Block>) -> Vec<Block> {
    let mut blocks = standard();
    blocks.extend(extra);
    blocks
}

fn spoken(change: &NetChangeDto, kind: Change) -> String {
    change
        .words
        .iter()
        .filter(|word| word.change == kind)
        .map(|word| word.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn only(changes: Vec<NetChangeDto>) -> NetChangeDto {
    assert_eq!(changes.len(), 1, "{changes:?}");
    changes.into_iter().next().unwrap()
}

#[test]
fn an_added_change_shows_its_whole_text_as_inserted() {
    let added = only(changes::between(
        &standard(),
        &with(vec![change(
            "c1",
            "s2",
            Effect::AddsTo,
            "Except for data breaches, capped at 3x.",
        )]),
    ));

    assert_eq!(added.kind, ChangeKind::Added);
    assert_eq!(spoken(&added, Change::Added), "Except for data breaches, capped at 3x.");
    assert!(added.words.iter().all(|word| word.change == Change::Added));
}

#[test]
fn a_removed_change_shows_its_whole_text_as_struck() {
    let removed = only(changes::between(
        &with(vec![change("c1", "s2", Effect::AddsTo, "Except for data breaches.")]),
        &standard(),
    ));

    assert_eq!(removed.kind, ChangeKind::Removed);
    assert_eq!(spoken(&removed, Change::Removed), "Except for data breaches.");
}

#[test]
fn an_edited_change_is_a_word_level_redline() {
    let edited = only(changes::between(
        &with(vec![change("c1", "s2", Effect::AddsTo, "Capped at 2x fees.")]),
        &with(vec![change("c1", "s2", Effect::AddsTo, "Capped at 3x fees.")]),
    ));

    assert_eq!(edited.kind, ChangeKind::Reworded);
    assert_eq!(spoken(&edited, Change::Removed), "2x");
    assert_eq!(spoken(&edited, Change::Added), "3x");
}

#[test]
fn retargeting_a_change_or_changing_its_effect_is_a_change() {
    let retargeted = only(changes::between(
        &with(vec![change("c1", "s2", Effect::AddsTo, "Same words.")]),
        &with(vec![change("c1", "s1", Effect::Replaces, "Same words.")]),
    ));

    assert_eq!(retargeted.kind, ChangeKind::Reworded);
    assert!(
        spoken(&retargeted, Change::Removed).contains("Adds to"),
        "{retargeted:?}"
    );
    assert!(
        spoken(&retargeted, Change::Added).contains("Replaces"),
        "{retargeted:?}"
    );
}

#[test]
fn an_added_section_of_the_terms_shows_its_text_too() {
    let mut newer = standard();
    newer.push(clause("s3", "Notices", "By email."));
    let added = only(changes::between(&standard(), &newer));

    assert_eq!(added.kind, ChangeKind::Added);
    assert!(spoken(&added, Change::Added).contains("By email."), "{added:?}");
}
