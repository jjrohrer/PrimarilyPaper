//! (ai) Defined-term checks: unused definitions, lowercase uses and terms used but never defined.

use app::domains::documents::blocks::{self, Block, BlockKind, Span};
use app::domains::documents::terms::{self, TermIssueKind};
use app::domains::documents::{self, DocumentKind};
use app::domains::{access, suggestions, teams};
use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

fn block(id: &str, kind: BlockKind, heading: Option<&str>, body: &str) -> Block {
    Block {
        id: id.into(),
        kind,
        heading: heading.map(Into::into),
        content: vec![Span::Text { text: body.into() }],
        children: vec![],
        amends: None,
    }
}

fn clause(id: &str, body: &str) -> Block {
    block(id, BlockKind::Clause, None, body)
}

fn issues(tree: &[Block]) -> Vec<(TermIssueKind, String, String)> {
    let compiled = blocks::compile(tree).unwrap();
    terms::check(&compiled.sections)
        .into_iter()
        .map(|issue| (issue.kind, issue.term, issue.section_id))
        .collect()
}

#[test]
fn flags_unused_lowercase_and_undefined_terms() {
    let found = issues(&[
        clause("purpose", "\"Purpose\" means evaluating a possible deal."),
        clause("ci", "\"Confidential Information\" means anything marked confidential."),
        clause("retention", "\"Retention Period\" means three years."),
        clause("use", "Each party uses Confidential Information only for the Purpose."),
        clause("slip", "Return all confidential information when asked."),
        clause(
            "order",
            "Fees are set out in the Order Form, and the Order Form controls.",
        ),
    ]);

    assert_eq!(
        found,
        vec![
            (TermIssueKind::Undefined, "Order Form".into(), "order".into()),
            (
                TermIssueKind::Lowercase,
                "Confidential Information".into(),
                "slip".into()
            ),
            (TermIssueKind::Unused, "Retention Period".into(), "retention".into()),
        ]
    );
}

#[test]
fn plain_words_in_the_defining_clause_are_not_a_slip() {
    let found = issues(&[
        clause(
            "sow",
            "Services are described in each statement of work signed by both parties (each, a \"Statement of Work\").",
        ),
        clause("use", "A Statement of Work may be changed in writing."),
    ]);
    assert_eq!(found, vec![]);
}

#[test]
fn recognises_how_agreements_define_and_use_terms() {
    let found = issues(&[
        block("provider", BlockKind::Field, Some("Provider"), "Acme"),
        clause(
            "train",
            "\"Train\" or \"Training\" means using data to improve a Model.",
        ),
        clause("model", "\"Model\" means a machine learning model."),
        clause(
            "activity",
            "\"High Risk Activity\" means anything that could hurt someone.",
        ),
        clause(
            "start",
            "This agreement starts on the date both sign (the \"Start Date\"). Provider will not Train Models on \
             data before the Start Date, use them for High Risk Activities, or use Training data outside the \
             Cover Page. Provider Models stay with Provider. Each Party signs. Disputes go to the courts of the \
             United States. THE SERVICE IS PROVIDED AS IS.",
        ),
    ]);

    assert_eq!(found, vec![], "{found:?}");
}

#[test]
fn renaming_a_term_changes_its_definition_and_every_use_but_not_ordinary_words() {
    let tree = vec![
        clause("def", "\"Activity\" means anything a Party does."),
        block(
            "uses",
            BlockKind::Clause,
            Some("Activity Limits"),
            "Each Activity counts. Activities add up; an Activity's cost and any Activity(s) are logged. Other activity doesn't count.",
        ),
        Block {
            content: vec![
                Span::Text { text: "See ".into() },
                Span::Ref { target: "def".into() },
                Span::Text {
                    text: " for Activity.".into(),
                },
            ],
            ..clause("refs", "")
        },
    ];

    let (renamed, places) = terms::rename(&tree, "Activity", "Event");

    assert_eq!(places, 7);
    let text = |index: usize| -> String {
        renamed[index]
            .content
            .iter()
            .map(|span| match span {
                Span::Text { text } => text.clone(),
                Span::Ref { target } => format!("[{target}]"),
            })
            .collect()
    };
    assert_eq!(text(0), "\"Event\" means anything a Party does.");
    assert_eq!(renamed[1].heading.as_deref(), Some("Event Limits"));
    assert_eq!(
        text(1),
        "Each Event counts. Events add up; an Event's cost and any Event(s) are logged. Other activity doesn't count."
    );
    assert_eq!(text(2), "See [def] for Event.");
    assert!(blocks::compile(&renamed).is_ok());

    let (back, _) = terms::rename(&renamed, "Event", "Activity");
    assert_eq!(back, tree, "renaming back restores the original, plurals included");
}

#[laravel::test]
async fn members_rename_a_term_everywhere_as_one_draft(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Team", true).await?;
    let agreement = documents::ops::create(
        &owner,
        team.id,
        DocumentKind::Agreement,
        "Deal",
        vec![
            clause("def", "\"Purpose\" means evaluating a deal."),
            clause("other", "\"Deal Room\" means the shared folder."),
            clause("use", "Use the Deal Room only for the Purpose."),
        ],
    )
    .await?;
    let url = format!("/agreements/{}/term-renames", agreement.id);
    let base = agreement.version_id;

    app.post(&url)
        .acting_as(&owner)
        .json(json!({ "base_version_id": base, "from": "Purpose", "to": "Deal Room" }))
        .await
        .assert_invalid(&["to"]);
    app.post(&url)
        .acting_as(&owner)
        .json(json!({ "base_version_id": base, "from": "Purpose", "to": "lowercase name" }))
        .await
        .assert_invalid(&["to"]);

    app.post(&url)
        .acting_as(&owner)
        .json(json!({ "base_version_id": base, "from": "Purpose", "to": "Evaluation" }))
        .await
        .assert_redirect();

    let editor = documents::status::editor(team.id, agreement.id).await?.unwrap();
    let terms: Vec<_> = editor
        .defined_terms
        .iter()
        .map(|term| (term.term.as_str(), term.uses))
        .collect();
    assert_eq!(terms, vec![("Evaluation", 1), ("Deal Room", 1)]);
    let history = documents::status::section_history(team.id, agreement.id, "use")
        .await?
        .unwrap();
    assert_eq!(
        history[0].summary.as_deref(),
        Some("Renamed \"Purpose\" to \"Evaluation\" in 2 places")
    );

    Ok(())
}

#[laravel::test]
async fn an_ai_reads_the_term_checks_and_proposes_a_rename_over_mcp(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Team", true).await?;
    let agreement = documents::ops::create(
        &owner,
        team.id,
        DocumentKind::Agreement,
        "Rider",
        app::seeders::sample_blocks(),
    )
    .await?;
    let token = access::ops::issue_token(&owner, team.id, "test").await?.plain_token;
    let call = |id: i64, tool: &str, arguments: serde_json::Value| json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": tool, "arguments": arguments } });

    let read = app
        .post("/api/mcp")
        .token(&token)
        .json(call(1, "get_agreement", json!({ "agreement_id": agreement.id })))
        .await;
    let read = read.json()["result"]["structuredContent"].clone();
    let names: Vec<&str> = read["defined_terms"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|term| term["term"].as_str())
        .collect();
    assert!(names.contains(&"AI Output"), "{names:?}");
    assert!(
        read["term_issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["kind"] == "undefined" && issue["term"] == "Confidential Information"),
        "{}",
        read["term_issues"]
    );

    let suggest = |id: i64, term: &str, to: &str| {
        call(
            id,
            "suggest_changes",
            json!({
                "agreement_id": agreement.id, "content_hash": agreement.content_hash, "reviewer": "test-model",
                "summary": "Clearer term.",
                "suggestions": [{ "kind": "rename_term", "term": term, "text": to, "rationale": "Plainer." }]
            }),
        )
    };
    for (term, to) in [
        ("AI Output", "Purpose"),
        ("Nothing Here", "Something"),
        ("AI Output", "lowercase"),
    ] {
        app.post("/api/mcp")
            .token(&token)
            .json(suggest(2, term, to))
            .await
            .assert_json_path("result.isError", true);
    }
    app.post("/api/mcp")
        .token(&token)
        .json(suggest(3, "AI Output", "Generated Content"))
        .await
        .assert_json_path("result.isError", false);

    let (_, clusters) = suggestions::status::for_document(team.id, agreement.id).await?.unwrap();
    let suggestion = &clusters[0].suggestions[0];
    assert_eq!(suggestion.kind, "rename_term");
    assert_eq!(suggestion.conflict, None);
    assert!(
        suggestion
            .renames
            .as_deref()
            .is_some_and(|text| text.contains("in 4 places")),
        "{:?}",
        suggestion.renames
    );

    suggestions::ops::accept(team.id, agreement.id, &owner, &[suggestion.id])
        .await?
        .unwrap();
    let editor = documents::status::editor(team.id, agreement.id).await?.unwrap();
    let names: Vec<&str> = editor.defined_terms.iter().map(|term| term.term.as_str()).collect();
    assert!(
        names.contains(&"Generated Content") && !names.contains(&"AI Output"),
        "{names:?}"
    );

    Ok(())
}

#[test]
fn a_change_using_the_company_or_the_employee_needs_them_named_somewhere() {
    use app::domains::documents::blocks::{Amendment, Effect};
    let change = |id: &str, body: &str| Block {
        amends: Some(Amendment {
            target: "use".into(),
            effect: Effect::AddsTo,
        }),
        ..block(id, BlockKind::Change, None, body)
    };
    let tree = |party_two: &str| {
        vec![
            block(
                "cover-party-1",
                BlockKind::Field,
                Some("Party 1"),
                "Lumen Labs, Inc. (the Company)",
            ),
            block("cover-party-2", BlockKind::Field, Some("Party 2"), party_two),
            clause("use", "Each party keeps the other's information secret."),
            change(
                "change-1",
                "The Employee assigns to the Company every invention made in the job.",
            ),
        ]
    };

    // (ai) "the Company" is named on the Cover Page; "the Employee" isn't, until Party 2 says "(Employee)".
    let undefined = |found: Vec<(TermIssueKind, String, String)>| {
        found
            .into_iter()
            .filter(|(kind, _, _)| *kind == TermIssueKind::Undefined)
            .map(|(_, term, _)| term)
            .collect::<Vec<_>>()
    };
    assert_eq!(undefined(issues(&tree("Sam Ortiz"))), vec!["Employee".to_string()]);
    assert!(undefined(issues(&tree("Sam Ortiz (Employee)"))).is_empty());
}

#[test]
fn a_new_change_goes_right_after_the_cover_page() {
    use app::domains::documents::blocks::Effect;
    use app::domains::documents::edits::{self, Edit};
    let tree = vec![
        block("title", BlockKind::Title, None, "Acme NDA"),
        block("cover-party-1", BlockKind::Field, Some("Party 1"), "Acme"),
        clause("use", "Each party keeps the other's information secret."),
        clause("term", "This lasts a year."),
    ];
    let edited = edits::apply(
        &tree,
        &Edit::AddChange {
            section_id: "change-1".into(),
            target: "term".into(),
            effect: Effect::Replaces,
            content: vec![Span::Text {
                text: "This lasts two years.".into(),
            }],
        },
    )
    .unwrap();
    let order: Vec<&str> = edited.iter().map(|block| block.id.as_str()).collect();
    assert_eq!(order, ["title", "cover-party-1", "change-1", "use", "term"]);

    // (ai) The hashed text reads the same way: Cover Page, the Changes with their introduction, then the terms.
    let text = blocks::compile(&edited).unwrap().canonical_text;
    let changes = text.find("Changes. Where they conflict").unwrap();
    assert!(text.find("Party 1:").unwrap() < changes);
    assert!(changes < text.find("Each party keeps").unwrap());
}

#[test]
fn every_template_publishes_a_standard_terms_fingerprint_the_checker_knows() {
    // (ai) check_pdf.py names a PDF's standard from its own table; it must hold every template's fingerprint.
    let checker = include_str!("../resources/checker/check_pdf.py");
    for template in app::domains::templates::status::all().unwrap() {
        assert_eq!(
            template.standard_sha256.len(),
            64,
            "{} has a Standard Terms block",
            template.slug
        );
        let name = format!("{} {}", template.publisher, template.title);
        assert!(
            checker.contains(&format!("\"{}\": (\"{name}\"", template.standard_sha256)),
            "check_pdf.py knows {name}"
        );
        assert!(checker.contains(&template.source_commit), "and its upstream commit");
        for earlier in &template.earlier_standard_sha256 {
            assert!(
                checker.contains(&format!("\"{earlier}\": (\"{name}\"")),
                "check_pdf.py still knows {name} as first imported"
            );
        }
    }
}

#[test]
fn the_standard_terms_check_ignores_the_cover_page_and_changes_but_not_the_terms() {
    use app::domains::documents::blocks::Effect;
    use app::domains::documents::edits::{self, Edit};
    let (template, tree) = app::domains::templates::status::find("common-paper-mutual-nda")
        .unwrap()
        .unwrap();
    let name = format!("{} {}", template.publisher, template.title);
    let check = |tree: &[Block]| {
        let text = blocks::compile(tree).unwrap().canonical_text;
        app::domains::templates::status::check_standard(Some(&name), &text)
            .unwrap()
            .unwrap()
    };
    assert!(check(&tree).matches);

    // (ai) Filling in the Cover Page and adding a Change leaves the Standard Terms as published.
    let mut deal = tree.clone();
    deal.iter_mut()
        .find(|block| block.id == "cover-party-1")
        .unwrap()
        .content = vec![Span::Text {
        text: "Lumen Labs, Inc.".into(),
    }];
    let target = deal
        .iter()
        .find(|block| block.kind == BlockKind::Clause)
        .unwrap()
        .id
        .clone();
    let deal = edits::apply(
        &deal,
        &Edit::AddChange {
            section_id: "change-1".into(),
            target,
            effect: Effect::AddsTo,
            content: vec![Span::Text {
                text: "Also return all notes.".into(),
            }],
        },
    )
    .unwrap();
    assert!(check(&deal).matches);

    // (ai) Changing a word of the terms themselves is caught.
    let mut edited = deal.clone();
    let clause = edited.iter_mut().find(|block| block.kind == BlockKind::Clause).unwrap();
    clause.content = vec![Span::Text {
        text: "Something else entirely.".into(),
    }];
    let result = check(&edited);
    assert!(!result.matches);
    assert_ne!(result.actual.as_deref(), Some(result.expected.as_str()));
}

#[test]
fn names_in_a_change_are_not_flagged_but_terms_used_as_defined_still_are() {
    use app::domains::documents::blocks::{Amendment, Effect};
    let change = |id: &str, body: &str| Block {
        amends: Some(Amendment {
            target: "use".into(),
            effect: Effect::AddsTo,
        }),
        ..block(id, BlockKind::Change, None, body)
    };
    let found = issues(&[
        block("cover-party-1", BlockKind::Field, Some("Party 1"), "Acme Widgets, Inc."),
        block("cover-party-2", BlockKind::Field, Some("Party 2"), "Globex Corporation"),
        clause("use", "Each party keeps the other's information secret."),
        // (ai) Party names from the Cover Page, and a product named once: names, not terms.
        change(
            "change-1",
            "Acme Widgets may host data on Microsoft Azure; Globex Corporation agrees.",
        ),
        // (ai) Used the way a defined term is ("the Service Levels"), and defined nowhere: still flagged.
        change("change-2", "Acme Widgets will meet the Service Levels."),
    ]);
    let undefined: Vec<String> = found
        .into_iter()
        .filter(|(kind, _, _)| *kind == TermIssueKind::Undefined)
        .map(|(_, term, _)| term)
        .collect();

    assert_eq!(undefined, vec!["Service Levels".to_string()]);
}

#[test]
fn a_section_number_typed_as_words_is_flagged_but_a_link_is_not() {
    // (ai) Editor review ED-8: "Section 2" typed out keeps pointing at whatever becomes Section 2 after a move.
    let mut linked = clause("linked", "This follows ");
    linked.content.push(Span::Ref { target: "rain".into() });
    linked.content.push(Span::Text {
        text: " when clauses move.".into(),
    });
    let found = issues(&[
        clause("rain", "Rain dates are agreed in advance."),
        clause(
            "typed",
            "Section 1 does not apply to clause 3.2(a), and Section 1 again.",
        ),
        linked,
    ]);

    assert_eq!(
        found,
        vec![
            (TermIssueKind::Unlinked, "Section 1".into(), "typed".into()),
            (TermIssueKind::Unlinked, "clause 3.2(a)".into(), "typed".into()),
        ]
    );
}

#[test]
fn a_plural_term_used_in_the_singular_is_not_undefined() {
    // (ai) Editor review ED-12: "Shoot Day" was flagged as undefined although "Shoot Days" is defined.
    let found = issues(&[
        clause("days", "\"Shoot Days\" means the days set out in the schedule."),
        clause("a", "Each Shoot Day starts at 7am."),
        clause("b", "A Shoot Day may be moved once."),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn uses_inside_a_longer_term_dont_count_for_the_shorter_one() {
    // (ai) Editor review ED-13: "Production" counted the uses of "Production Company" as its own.
    let compiled = blocks::compile(&[
        clause("p", "\"Production\" means the film."),
        clause("pc", "\"Production Company\" means Acme Films."),
        clause(
            "u",
            "The Production Company makes the Production. The Production Company pays.",
        ),
    ])
    .unwrap();
    let defined = terms::defined(&compiled.sections);
    let uses = |term: &str| defined.iter().find(|each| each.term == term).unwrap().uses;
    assert_eq!(uses("Production"), 1);
    assert_eq!(uses("Production Company"), 2);
}

#[test]
fn renaming_a_plural_term_keeps_its_singular_uses_singular() {
    let mut tree = vec![
        clause("days", "\"Shoot Days\" means the scheduled days."),
        clause("a", "Each Shoot Day starts at 7am."),
    ];
    tree = terms::rename(&tree, "Shoot Days", "Filming Days").0;
    let compiled = blocks::compile(&tree).unwrap();
    assert!(
        compiled.canonical_text.contains("Each Filming Day starts"),
        "{}",
        compiled.canonical_text
    );
}
