//! (ai) Agreements on standard terms: the standard is locked, and Changes say what this deal does differently.

use app::domains::documents::blocks::{self, Amendment, Block, BlockKind, Effect, Span};
use app::domains::{access, documents, suggestions, teams};
use app::models::User;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

fn text(value: &str) -> Vec<Span> {
    vec![Span::Text { text: value.into() }]
}

fn clause(id: &str, heading: &str, body: &str) -> Block {
    Block {
        id: id.into(),
        kind: BlockKind::Clause,
        heading: Some(heading.into()),
        content: text(body),
        children: vec![],
        amends: None,
    }
}

fn change(id: &str, target: &str, effect: Effect, body: &str) -> Block {
    Block {
        id: id.into(),
        kind: BlockKind::Change,
        heading: None,
        content: text(body),
        children: vec![],
        amends: Some(Amendment {
            target: target.into(),
            effect,
        }),
    }
}

#[test]
fn changes_are_numbered_point_at_a_section_and_print_after_a_precedence_line() {
    let compiled = blocks::compile(&[
        clause("pay", "Payment", "Pay in 30 days."),
        clause("cap", "Liability", "Capped."),
        change("c1", "pay", Effect::Replaces, "Pay in 45 days."),
        change("c2", "cap", Effect::Removes, ""),
    ])
    .unwrap();

    assert!(compiled.canonical_text.contains(
        "Changes. Where they conflict, these Changes control over the Cover Page and the Standard Terms.\n\n\
         Change 1 (replaces Section 1). Pay in 45 days.\n\nChange 2 (removes Section 2)."
    ));
    let first = compiled.find("c1").unwrap();
    assert_eq!(first.label.as_deref(), Some("Change 1"));
    assert_eq!(first.amends.as_ref().unwrap().reference, "Section 1");

    for bad in [
        vec![
            clause("pay", "Payment", "x"),
            change("c", "nowhere", Effect::AddsTo, "More."),
        ],
        vec![clause("pay", "Payment", "x"), change("c", "pay", Effect::Replaces, "")],
    ] {
        let problems = blocks::compile(&bad).unwrap_err();
        assert!(
            problems
                .0
                .iter()
                .any(|problem| matches!(problem, blocks::Problem::BadChange(_))),
            "{problems}"
        );
    }
}

struct Started {
    user: User,
    team: Uuid,
    id: Uuid,
}

async fn start_nda(app: &Application) -> laravel::Result<Started> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Acme NDA")])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team.id).await?[0].id;

    Ok(Started {
        user,
        team: team.id,
        id,
    })
}

async fn save(app: &Application, started: &Started, tree: &[Block]) -> laravel::Result<()> {
    let view = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    app.post(format!("/agreements/{}/drafts", started.id))
        .acting_as(&started.user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(tree).unwrap(),
            "summary": "Edited",
        }))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn the_standard_terms_are_locked_but_the_cover_page_and_changes_are_not(app: Application) -> laravel::Result<()> {
    let started = start_nda(&app).await?;
    let view = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    assert_eq!(
        view.standard.as_deref(),
        Some("Common Paper Mutual Non-Disclosure Agreement")
    );
    let tree = documents::status::blocks_at(view.version_id).await?.unwrap();

    let mut reworded = tree.clone();
    reworded.iter_mut().find(|block| block.id == "s1").unwrap().content = text("We edited the standard.");
    save(&app, &started, &reworded).await?;
    let after = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    assert_eq!(after.version, view.version, "editing the standard terms is refused");

    let mut allowed = tree.clone();
    allowed
        .iter_mut()
        .find(|block| block.id == "cover-governing-law")
        .unwrap()
        .content = text("Delaware");
    allowed.push(change("change-1", "s2", Effect::AddsTo, "Also covers source code."));
    save(&app, &started, &allowed).await?;
    let after = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    assert_ne!(after.version, view.version);
    assert!(
        after
            .canonical_text
            .contains("Change 1 (adds to Section 2). Also covers source code.")
    );

    // (ai) Renaming changes only the title, which isn't part of the standard.
    app.put(format!("/agreements/{}", started.id))
        .acting_as(&started.user)
        .form([("name", "Acme NDA (final)")])
        .await
        .assert_redirect();
    assert_eq!(
        documents::status::list_for_team(started.team).await?[0].title,
        "Acme NDA (final)"
    );

    Ok(())
}

#[laravel::test]
async fn a_blank_agreement_stays_freely_editable(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    app.post("/templates/blank/agreements")
        .acting_as(&user)
        .form([("name", "Ours")])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team.id).await?[0].id;
    let view = documents::status::current_in_team(team.id, id).await?.unwrap();
    assert_eq!(view.standard, None);
    let mut tree = documents::status::blocks_at(view.version_id).await?.unwrap();
    tree[1].content = text("Our own words.");
    save(
        &app,
        &Started {
            user,
            team: team.id,
            id,
        },
        &tree,
    )
    .await?;
    assert_ne!(
        documents::status::current_in_team(team.id, id).await?.unwrap().version,
        view.version
    );

    Ok(())
}

#[laravel::test]
async fn an_ai_proposes_a_change_instead_of_editing_the_standard(app: Application) -> laravel::Result<()> {
    let started = start_nda(&app).await?;
    let view = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    let token = access::ops::issue_token(&started.user, started.team, "test")
        .await?
        .plain_token;
    let suggest = |suggestion: serde_json::Value| {
        json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "suggest_changes", "arguments": {
            "agreement_id": started.id, "content_hash": view.content_hash, "reviewer": "test-model",
            "summary": "Tighter.", "suggestions": [suggestion] } } })
    };

    let got = app
        .post("/api/mcp")
        .token(&token)
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "get_agreement", "arguments": { "agreement_id": started.id } } }))
        .await;
    assert_eq!(
        got.json()["result"]["structuredContent"]["standard"],
        "Common Paper Mutual Non-Disclosure Agreement"
    );

    let refused = app
        .post("/api/mcp")
        .token(&token)
        .json(suggest(
            json!({ "kind": "reword", "section": "1", "text": "Different.", "rationale": "x" }),
        ))
        .await;
    refused.assert_json_path("result.isError", true);
    assert!(
        refused.json()["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("add_change")
    );

    app.post("/api/mcp")
        .token(&token)
        .json(suggest(json!({ "kind": "add_change", "section": "2", "effect": "replaces", "text": "Only for the Purpose.", "rationale": "Narrower." })))
        .await
        .assert_json_path("result.isError", false);

    let (_, clusters) = suggestions::status::for_document(started.team, started.id)
        .await?
        .unwrap();
    let suggestion = &clusters[0].suggestions[0];
    assert_eq!(suggestion.kind, "add_change");
    let accepted = suggestions::ops::accept(started.team, started.id, &started.user, &[suggestion.id])
        .await?
        .unwrap();
    assert!(
        accepted
            .canonical_text
            .contains("Change 1 (replaces Section 2). Only for the Purpose.")
    );

    Ok(())
}

#[test]
fn a_change_can_refer_to_another_section_by_id_and_prints_its_number() {
    let mut extra = change("c1", "pay", Effect::AddsTo, "");
    extra.content = vec![
        Span::Text {
            text: "Late payments also breach ".into(),
        },
        Span::Ref { target: "cap".into() },
        Span::Text { text: ".".into() },
    ];
    let compiled = blocks::compile(&[
        clause("pay", "Payment", "Pay in 30 days."),
        clause("cap", "Liability", "Capped."),
        extra,
    ])
    .unwrap();

    assert!(
        compiled
            .canonical_text
            .contains("Change 1 (adds to Section 1). Late payments also breach Section 2."),
        "{}",
        compiled.canonical_text
    );
}

#[test]
fn agreements_started_before_the_lock_are_locked_only_while_their_terms_are_untouched() {
    let summary = "Started from the Common Paper Mutual Non-Disclosure Agreement (CC BY 4.0)";
    let started = vec![
        clause("use", "Use", "Only for the Purpose."),
        clause("term", "Term", "Two years."),
    ];
    let mut with_a_change = started.clone();
    with_a_change.push(change("c1", "term", Effect::Replaces, "Three years."));

    let (standard, fingerprint) = documents::status::standard_to_lock(summary, &started, &with_a_change).unwrap();
    assert_eq!(standard, "Common Paper Mutual Non-Disclosure Agreement");
    assert_eq!(fingerprint, blocks::standard_fingerprint(&started));

    let mut edited = started.clone();
    edited[1] = clause("term", "Term", "Three years.");
    assert_eq!(documents::status::standard_to_lock(summary, &started, &edited), None);
    assert_eq!(
        documents::status::standard_to_lock("Started a blank agreement", &started, &started),
        None
    );
}

#[laravel::test]
async fn on_standard_terms_only_the_cover_page_and_changes_are_checked_for_defined_terms(
    app: Application,
) -> laravel::Result<()> {
    let started = start_nda(&app).await?;
    let editor = documents::status::editor(started.team, started.id).await?.unwrap();
    // (ai) Common Paper's own text has lowercase uses of its terms; those aren't this agreement's to fix.
    assert_eq!(editor.term_issues, vec![]);

    let target = editor
        .blocks
        .iter()
        .find(|block| block.kind == BlockKind::Clause)
        .unwrap()
        .id
        .clone();
    let mut tree = editor.blocks.clone();
    tree.push(change(
        "c1",
        &target,
        Effect::AddsTo,
        "The receiving party also deletes copies on request.",
    ));
    save(&app, &started, &tree).await?;

    let issues = documents::status::editor(started.team, started.id)
        .await?
        .unwrap()
        .term_issues;
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert_eq!(issues[0].section_id, "c1");
    assert_eq!(issues[0].term, "Receiving Party");
    assert_eq!(issues[0].reference.as_deref(), Some("Change 1"));

    Ok(())
}

#[laravel::test]
async fn terms_defined_in_locked_standard_terms_cannot_be_renamed(app: Application) -> laravel::Result<()> {
    let started = start_nda(&app).await?;
    let before = documents::status::editor(started.team, started.id).await?.unwrap();
    let term = before.defined_terms[0].term.clone();

    app.post(format!("/agreements/{}/term-renames", started.id))
        .acting_as(&started.user)
        .json(json!({ "base_version_id": before.version_id, "from": term, "to": "Something Else" }))
        .await
        .assert_redirect();

    let after = documents::status::editor(started.team, started.id).await?.unwrap();
    assert_eq!(after.version_id, before.version_id, "nothing was saved");

    Ok(())
}

#[test]
fn a_section_a_change_amends_says_so_without_changing_its_text() {
    // (ai) Lawyer round 4, item 6: Section 2 printed in full on the sign page though Change 1 removed it.
    let plain = blocks::compile(&[
        clause("pay", "Payment", "Pay in 30 days."),
        clause("cap", "Liability", "Capped."),
    ])
    .unwrap();
    let compiled = blocks::compile(&[
        clause("pay", "Payment", "Pay in 30 days."),
        clause("cap", "Liability", "Capped."),
        change("c1", "cap", Effect::Removes, ""),
    ])
    .unwrap();
    let cap = compiled.find("cap").unwrap();
    assert_eq!(cap.amended_by.len(), 1);
    assert_eq!(cap.amended_by[0].label, "Change 1");
    assert_eq!(cap.amended_by[0].effect, Effect::Removes);
    assert!(compiled.find("pay").unwrap().amended_by.is_empty());
    // (ai) The note is for the page: the standard section's own text is unchanged.
    assert_eq!(cap.text, plain.find("cap").unwrap().text);
}

#[laravel::test]
async fn a_typed_section_number_on_standard_terms_is_a_reference(app: Application) -> laravel::Result<()> {
    // (ai) ED-19 (JJ): standard sections never move, so "Section 2" in a Cover Page field means Section 2 for good.
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Typed refs")])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team.id).await?[0].id;
    let view = documents::status::current_in_team(team.id, id).await?.unwrap();
    let mut tree: Vec<Block> = documents::status::blocks_at(view.version_id).await?.unwrap();
    tree.iter_mut()
        .find(|block| block.id == "cover-purpose")
        .unwrap()
        .content = text("Evaluating a deal, subject to Section 2 and Section 14.");
    app.post(format!("/agreements/{id}/drafts"))
        .acting_as(&user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(&tree).unwrap(),
            "summary": "Purpose",
        }))
        .await
        .assert_redirect();

    let view = documents::status::current_in_team(team.id, id).await?.unwrap();
    let purpose = view
        .sections
        .iter()
        .find(|section| section.id == "cover-purpose")
        .unwrap();
    let second = view.find_section("2").unwrap().id.clone();
    assert!(purpose.spans.iter().any(|span| matches!(
        span,
        blocks::ResolvedSpan::Ref { target, label } if *target == second && label == "Section 2"
    )));
    // (ai) Only the number the standard doesn't have is still flagged, and the text itself is unchanged.
    let issues = documents::status::term_issues(&view.sections, true);
    let unlinked: Vec<&str> = issues
        .iter()
        .filter(|issue| issue.kind == app::domains::documents::terms::TermIssueKind::Unlinked)
        .map(|issue| issue.term.as_str())
        .collect();
    assert_eq!(unlinked, vec!["Section 14"]);
    assert!(purpose.text.contains("subject to Section 2 and Section 14"));

    Ok(())
}
