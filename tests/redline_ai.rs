//! (ai) The redline of an agreement against the one it was copied from: the whole text with every change marked, as a
//! PDF to print or send.

use app::domains::documents::blocks::{Block, BlockKind, Span};
use app::domains::documents::diff::{Change, WordChangeDto};
use app::domains::documents::redline::{self, MarkedSectionDto};
use app::domains::documents::{self, DocumentKind};
use app::domains::teams;
use app::domains::versioning::VersionBump;
use app::models::User;
use laravel::testing::prelude::*;

fn block(id: &str, kind: BlockKind, heading: Option<&str>, text: &str, children: Vec<Block>) -> Block {
    Block {
        id: id.to_string(),
        kind,
        heading: heading.map(str::to_string),
        content: vec![Span::Text { text: text.to_string() }],
        children,
        amends: None,
    }
}

fn clause(id: &str, heading: &str, text: &str) -> Block {
    block(id, BlockKind::Clause, Some(heading), text, vec![])
}

fn older() -> Vec<Block> {
    vec![
        block("title", BlockKind::Title, None, "Consulting Agreement", vec![]),
        clause("services", "Services", "Consultant provides design services."),
        clause("travel", "Travel", "Client pays for travel."),
        block(
            "fees",
            BlockKind::Clause,
            Some("Fees"),
            "Client pays $10,000 a month, within 30 days.",
            vec![block(
                "rates",
                BlockKind::Table,
                None,
                "Role | Rate\nAnalyst | $120\nEngineer | $180",
                vec![],
            )],
        ),
        clause("term", "Term", "One year."),
        clause("law", "Law", "Colorado."),
    ]
}

fn newer() -> Vec<Block> {
    vec![
        block("title", BlockKind::Title, None, "Consulting Agreement", vec![]),
        clause("law", "Governing Law", "Colorado."),
        clause("services", "Services", "Consultant provides design services."),
        block(
            "fees",
            BlockKind::Clause,
            Some("Fees"),
            "Client pays $12,000 a month, within 30 days.",
            vec![block(
                "rates",
                BlockKind::Table,
                None,
                "Role | Rate\nPartner | $400\nAnalyst | $150\nEngineer | $180",
                vec![],
            )],
        ),
        clause("term", "Term", "One year."),
        clause("privacy", "Privacy", "Consultant keeps Client data private."),
    ]
}

fn shown(words: &[WordChangeDto]) -> String {
    words
        .iter()
        .map(|word| match word.change {
            Change::Same => word.text.clone(),
            Change::Added => format!("+{}+", word.text),
            Change::Removed => format!("-{}-", word.text),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_whole_agreement_shows_with_each_change_marked_where_it_is() {
    let marked = redline::between(&older(), &newer());
    let line = |section: &MarkedSectionDto| {
        format!(
            "{} {} {}",
            section.label.clone().unwrap_or_default(),
            shown(&section.heading),
            shown(&section.words)
        )
        .trim()
        .to_string()
    };
    let lines: Vec<String> = marked.iter().map(line).collect();
    assert_eq!(
        lines,
        [
            "Consulting Agreement",
            "1. +Governing+ Law. Colorado.",
            "2. Services. Consultant provides design services.",
            "2. -Travel.- -Client pays for travel.-",
            "3. Fees. Client pays -$10,000- +$12,000+ a month, within 30 days.",
            "",
            "4. Term. One year.",
            "5. +Privacy.+ +Consultant keeps Client data private.+",
        ]
    );
    assert_eq!(marked[1].moved_from.as_deref(), Some("Section 5"));
    assert_eq!(
        marked.iter().map(MarkedSectionDto::changed).collect::<Vec<_>>(),
        [false, true, false, true, true, true, false, true]
    );

    let rows: Vec<String> = marked[5]
        .rows
        .iter()
        .map(|row| row.iter().map(|cell| shown(cell)).collect::<Vec<_>>().join(" | "))
        .collect();
    assert_eq!(
        rows,
        [
            "Role | Rate",
            "+Partner+ | +$400+",
            "Analyst | -$120- +$150+",
            "Engineer | $180"
        ]
    );
}

#[laravel::test]
async fn the_redline_downloads_as_a_pdf_for_the_team_only(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let old = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Acme 2025", older()).await?;
    app.get(format!("/agreements/{}/comparison/pdf", old.id))
        .acting_as(&owner)
        .await
        .assert_not_found();

    let response = app
        .post(format!("/agreements/{}/copies", old.id))
        .acting_as(&owner)
        .form([("name", "Acme 2026")])
        .await;
    let location = response.header("location").unwrap().to_string();
    let copy: laravel::str::Uuid = location.split('/').nth_back(1).unwrap().parse().unwrap();
    documents::ops::revise(team.id, copy, VersionBump::Build, newer())
        .await?
        .unwrap();

    let url = format!("/agreements/{copy}/comparison/pdf");
    let pdf = app.get(&url).acting_as(&owner).await;
    pdf.assert_ok().assert_header("content-type", "application/pdf");
    let redline = documents::status::source_redline(team.id, copy).await?.unwrap();
    let bytes = app::domains::verification::pdf::render_redline(&redline)?;
    let text = pdf_extract::extract_text_from_mem(&bytes).unwrap();
    for words in [
        "Acme 2025",
        "(draft)",
        "$10,000",
        "$12,000",
        "Moved from Section 5",
        "Partner",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
    if let Ok(path) = std::env::var("REDLINE_PDF") {
        std::fs::write(path, &bytes)?;
    }

    let stranger = User::factory().create().await?;
    app.get(&url).acting_as(&stranger).await.assert_not_found();

    Ok(())
}
