//! (ai) Defined-term checks: unused definitions, lowercase uses and terms used but never defined.

use app::domains::documents::blocks::{self, Block, BlockKind, Span};
use app::domains::documents::terms::{self, TermIssueKind};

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
