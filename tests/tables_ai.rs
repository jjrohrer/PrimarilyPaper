//! (ai) Tables in agreements (a fee schedule): stored and hashed as text, a line per row, and drawn as a real table in
//! the PDF.

use app::domains::documents::blocks::{self, Block, BlockKind, Problem, Span, table_rows, table_text};
use app::domains::documents::{self, DocumentKind, changes, merge};
use app::domains::teams;
use app::domains::versioning::PublishBump;
use app::models::User;
use laravel::testing::prelude::*;

fn block(id: &str, kind: BlockKind, text: &str, children: Vec<Block>) -> Block {
    Block {
        id: id.to_string(),
        kind,
        heading: None,
        content: vec![Span::Text { text: text.to_string() }],
        children,
        amends: None,
    }
}

fn agreement(table: &str) -> Vec<Block> {
    vec![
        block("title", BlockKind::Title, "Fees", vec![]),
        block(
            "fees",
            BlockKind::Clause,
            "Client pays these rates.",
            vec![block("rates", BlockKind::Table, table, vec![])],
        ),
    ]
}

#[test]
fn rows_and_cells_survive_the_trip_through_text() {
    let rows = vec![
        vec!["Role".to_string(), "Rate | hour".to_string(), "Note".to_string()],
        vec!["Analyst".to_string(), "$120".to_string(), String::new()],
    ];
    assert_eq!(table_text(&rows), "Role | Rate \\| hour | Note\nAnalyst | $120 | ");
    assert_eq!(table_rows(&table_text(&rows)), rows);
    assert_eq!(
        table_rows("a | b\nc"),
        [["a", "b"], ["c", ""]],
        "short rows are filled in"
    );
}

#[test]
fn the_hashed_text_has_a_line_per_row() {
    let compiled = blocks::compile(&agreement("Role | Rate\nAnalyst | $120")).unwrap();
    assert_eq!(
        compiled.canonical_text,
        "# Fees\n\n1. Client pays these rates.\n\n    Role | Rate\n    Analyst | $120\n"
    );

    let empty = blocks::compile(&agreement(" | \n | ")).unwrap_err();
    assert_eq!(empty.0, [Problem::BadTable("rates".to_string())]);
}

#[test]
fn a_changed_cell_shows_as_that_cell() {
    let (old, new) = (
        agreement("Role | Rate\nAnalyst | $120"),
        agreement("Role | Rate\nAnalyst | $150"),
    );
    let found = changes::between(&old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].after.as_deref(), Some("Table"));
    let changed: Vec<&str> = found[0]
        .words
        .iter()
        .filter(|word| word.change != documents::diff::Change::Same)
        .map(|word| word.text.as_str())
        .collect();
    assert_eq!(changed, ["$120", "$150"]);
    assert_eq!(merge::merge(&old, &old, &new), Some(new));
}

#[laravel::test]
async fn a_long_table_with_empty_cells_prints(_app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let mut table = "Role | Hourly rate | What is included".to_string();
    for row in 1..=60 {
        let note = if row % 7 == 0 {
            ""
        } else {
            "Planning, delivery and a written summary every month for the whole term"
        };
        table.push_str(&format!("\nConsultant {row} | ${} | {note}", 100 + row));
    }
    let draft = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Fees", agreement(&table)).await?;
    let published = documents::ops::publish(team.id, draft.id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    let printout = app::domains::verification::status::printout(team.id, draft.id, published.version_id)
        .await?
        .unwrap();
    let pdf = app::domains::verification::pdf::render(&printout)?;
    let pages = pdf_extract::extract_text_from_mem_by_pages(&pdf).unwrap();
    let with_rows: Vec<&String> = pages.iter().filter(|page| page.contains("Planning")).collect();
    assert!(with_rows.len() >= 2, "60 rows run onto another page");
    assert!(
        with_rows.iter().all(|page| page.contains("Hourly rate")),
        "each page repeats the header"
    );
    assert!(pages.iter().any(|page| page.contains("Consultant 60")));
    if let Ok(path) = std::env::var("TABLE_PDF") {
        std::fs::write(path, pdf)?;
    }

    Ok(())
}
