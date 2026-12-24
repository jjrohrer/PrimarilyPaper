use std::io::Write;

use app::domains::documents::blocks::{self, Block, BlockKind, Span};
use app::domains::documents::{self, DocumentKind};
use app::domains::imports::convert::{self, ConvertError, from_lines};
use app::domains::versioning::PublishBump;
use app::domains::{hashing, teams};
use app::models::User;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

// (ai) Importing an old contract (JJ, 2026-12-24: "upload the old word document or PDF, and start working on a new
// version", segregated into an engagement). The file is kept byte for byte as the original; the conversion is an
// agreement the team edits; marking it checked publishes the old contract as the version later changes are measured
// against.

fn text(block: &Block) -> String {
    block
        .content
        .iter()
        .map(|span| match span {
            Span::Text { text } => text.clone(),
            Span::Ref { target } => target.clone(),
        })
        .collect()
}

#[test]
fn decimal_numbering_nests_and_run_in_headings_split() {
    let (title, blocks) = from_lines(
        "SERVICES AGREEMENT\n\nThis agreement is between Acme and Me.\n\n1. Definitions. The following terms apply.\n1.1 \"Services\" means the work.\n(a) design;\n(b) build.\n2. Fees\nClient pays monthly.\n\n3\n",
    );

    assert_eq!(title.as_deref(), Some("SERVICES AGREEMENT"));
    let top: Vec<(BlockKind, Option<&str>)> = blocks
        .iter()
        .map(|block| (block.kind, block.heading.as_deref()))
        .collect();
    assert_eq!(
        top,
        [
            (BlockKind::Title, None),
            (BlockKind::Paragraph, None),
            (BlockKind::Clause, Some("Definitions")),
            (BlockKind::Clause, Some("Fees")),
        ]
    );
    assert_eq!(text(&blocks[2]), "The following terms apply.");
    assert_eq!(blocks[2].children[0].children.len(), 2, "(a) and (b) sit under 1.1");
    assert_eq!(
        text(&blocks[3]),
        "Client pays monthly.",
        "a heading line takes the text under it"
    );
    assert!(blocks::compile(&blocks).is_ok());
}

#[test]
fn a_sentence_starting_with_a_number_is_not_a_clause() {
    let (_, blocks) =
        from_lines("Agreement\n\n30 days after notice, either party may end it.\n\n2026 was a good year.\n");
    assert!(blocks[1..].iter().all(|block| block.kind == BlockKind::Paragraph));
}

#[test]
fn page_numbers_drop_and_hyphenated_words_keep_their_hyphen() {
    let (_, blocks) = from_lines("Agreement\n\n1. Term\nA non-\nexclusive licence runs a year.\nPage 2 of 3\n- 4 -\n");
    assert_eq!(blocks[1].heading.as_deref(), Some("Term"));
    assert_eq!(
        text(&blocks[1]),
        "A non-exclusive licence runs a year.",
        "a hyphen at a line end is kept"
    );
    assert_eq!(blocks.len(), 2);
}

#[test]
fn files_that_are_neither_word_nor_pdf_are_refused() {
    assert_eq!(convert::convert(b"hello"), Err(ConvertError::Unrecognised));
}

/// (ai) A small Word file: a Title-styled line, a Heading 1, Word-numbered clauses at two levels, and plain text.
fn word_file() -> Vec<u8> {
    let paragraph = |style: Option<&str>, level: Option<u8>, text: &str| {
        let style = style
            .map(|style| format!("<w:pStyle w:val=\"{style}\"/>"))
            .unwrap_or_default();
        let numbering = level
            .map(|level| format!("<w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"1\"/></w:numPr>"))
            .unwrap_or_default();
        format!("<w:p><w:pPr>{style}{numbering}</w:pPr><w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r></w:p>")
    };
    let body = [
        paragraph(Some("Title"), None, "Consulting Agreement"),
        paragraph(None, None, "Between Acme Corp and Me."),
        paragraph(Some("Heading1"), None, "Services"),
        paragraph(None, Some(1), "Consultant will design the site."),
        paragraph(None, Some(1), "Consultant will build the site &amp; host it."),
        paragraph(None, Some(0), "Fees. Acme pays $10,000 a month."),
    ]
    .concat();
    let document = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}</w:body></w:document>"
    );
    let styles = "<?xml version=\"1.0\"?><w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:style w:styleId=\"Title\"><w:name w:val=\"Title\"/></w:style><w:style w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/></w:style></w:styles>";

    let mut bytes = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut bytes);
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("word/document.xml", options).unwrap();
    zip.write_all(document.as_bytes()).unwrap();
    zip.start_file("word/styles.xml", options).unwrap();
    zip.write_all(styles.as_bytes()).unwrap();
    zip.finish().unwrap();
    bytes.into_inner()
}

#[test]
fn a_word_file_converts_by_its_styles_and_numbering() {
    let converted = convert::convert(&word_file()).unwrap();

    assert_eq!(converted.format, convert::Format::Word);
    assert_eq!(converted.title.as_deref(), Some("Consulting Agreement"));
    let blocks = converted.blocks;
    assert_eq!(blocks[1].kind, BlockKind::Paragraph);
    assert_eq!(blocks[2].heading.as_deref(), Some("Services"));
    let services: Vec<String> = blocks[2].children.iter().map(text).collect();
    assert_eq!(
        services,
        [
            "Consultant will design the site.",
            "Consultant will build the site & host it."
        ]
    );
    assert_eq!(blocks[3].heading.as_deref(), Some("Fees"));
    assert_eq!(text(&blocks[3]), "Acme pays $10,000 a month.");
    assert!(blocks::compile(&blocks).is_ok());
}

#[laravel::test]
async fn an_imported_contract_keeps_its_original_in_a_new_engagement(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let file = word_file();

    let response = app
        .post("/imports")
        .acting_as(&owner)
        .form([("name", ""), ("engagement", "new"), ("new_engagement", "Acme Corp")])
        .attach("file", Attachment::from_data(file.clone(), "Acme consulting 2024.docx"))
        .await;
    response.assert_valid(&["file", "name", "engagement", "new_engagement"]);
    let agreements = documents::status::list_for_team(team.id).await?;
    let agreement = &agreements[0];
    response.assert_redirect_to(format!("/agreements/{}/edit", agreement.id));
    assert_eq!(
        agreement.title, "Consulting Agreement",
        "named from the contract's own title"
    );

    let engagements = app::domains::engagements::status::list_for_team(team.id).await?;
    assert_eq!(engagements.len(), 1);
    assert_eq!(engagements[0].name, "Acme Corp");
    assert_eq!(agreement.engagement_id, Some(engagements[0].id));

    let original = app::domains::imports::status::original_of(agreement.id).await?.unwrap();
    assert_eq!(
        original.sha256,
        hashing::sha256_bytes(&file),
        "fingerprinted as uploaded"
    );
    assert_eq!(original.file_name, "Acme consulting 2024.docx");
    assert_eq!(original.checked_at, None);

    let download = app
        .get(format!("/agreements/{}/original", agreement.id))
        .acting_as(&owner)
        .await;
    download.assert_ok().assert_download("Acme consulting 2024.docx");
    assert_eq!(
        download.text(),
        String::from_utf8_lossy(&file),
        "the file exactly as uploaded"
    );

    app.get(format!("/agreements/{}/edit", agreement.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("original.file_name", "Acme consulting 2024.docx");

    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    app.get(format!("/agreements/{}/original", agreement.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn checking_the_conversion_publishes_it_as_the_original(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let id = app::domains::imports::ops::import(&owner, team.id, "old.docx", word_file(), Some("Acme 2024"), None)
        .await?
        .unwrap();

    app.put(format!("/agreements/{id}/original"))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let summary = documents::status::list_for_team(team.id).await?.remove(0);
    assert_eq!(summary.published.as_deref(), Some("1.0"));
    let original = app::domains::imports::status::original_of(id).await?.unwrap();
    assert_eq!(original.checked_by.as_deref(), Some(owner.name.as_str()));

    Ok(())
}

#[laravel::test]
async fn a_checked_original_cannot_be_edited_until_it_is_opened_for_corrections(
    app: Application,
) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let id = app::domains::imports::ops::import(&owner, team.id, "old.docx", word_file(), Some("Acme 2024"), None)
        .await?
        .unwrap();
    let check = format!("/agreements/{id}/original");
    app.put(&check).acting_as(&owner).await.assert_redirect();

    let checked = documents::status::editor(team.id, id).await?.unwrap();
    let mut edited = checked.blocks.clone();
    edited[0].content = vec![Span::Text {
        text: "Corrected title".to_string(),
    }];
    let save = async |base| {
        documents::ops::save_edit(team.id, id, &owner, base, edited.clone(), "Edited the title")
            .await
            .map(Option::unwrap)
    };
    assert!(matches!(
        save(checked.version_id).await?,
        Err(documents::EditRefusal::Original)
    ));
    assert!(
        documents::ops::rename_term(team.id, id, &owner, checked.version_id, "Client", "Customer")
            .await?
            .unwrap()
            .is_err()
    );

    app.delete(format!("{check}/check"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    save(checked.version_id).await?.unwrap();
    app.put(&check).acting_as(&owner).await.assert_redirect();
    let summary = documents::status::list_for_team(team.id).await?.remove(0);
    assert_eq!(summary.published.as_deref(), Some("1.1"));

    Ok(())
}

#[laravel::test]
async fn a_pdf_with_real_text_imports(_app: Application) -> laravel::Result<()> {
    // (ai) The app's own printout is a real PDF with text: import it as if it were an old contract.
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let (_, blocks) =
        from_lines("Old Agreement\n\n1. Term\nThis agreement lasts one year.\n2. Fees\nAcme pays monthly.\n");
    let draft = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Old Agreement", blocks).await?;
    let published = documents::ops::publish(team.id, draft.id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    let printout = app::domains::verification::status::printout(team.id, draft.id, published.version_id)
        .await?
        .unwrap();
    let pdf = app::domains::verification::pdf::render(&printout)?;

    let converted = convert::convert(&pdf).unwrap();
    let all_text: String = converted
        .blocks
        .iter()
        .map(|block| format!("{} {}", block.heading.clone().unwrap_or_default(), text(block)))
        .collect();
    assert!(all_text.contains("This agreement lasts one year."), "{all_text}");
    assert!(all_text.contains("Acme pays monthly."), "{all_text}");

    Ok(())
}

#[laravel::test]
async fn a_file_that_is_not_a_contract_is_refused_with_a_reason(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    teams::ops::create_team(&mut owner, "Studio", true).await?;

    app.post("/imports")
        .acting_as(&owner)
        .attach("file", Attachment::from_data(b"not a contract".to_vec(), "notes.docx"))
        .await
        .assert_invalid(&["file"]);

    Ok(())
}

// (ai) JJ's case end to end: import the old contract, check it, start the new agreement as a copy, change it, publish,
// compare its versions and compare it with the previous agreement, then export the PDF.
#[laravel::test]
async fn the_next_contract_starts_from_the_imported_one_and_compares_with_it(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Studio", true).await?;
    let old =
        app::domains::imports::ops::import(&owner, team.id, "acme-2024.docx", word_file(), Some("Acme 2024"), None)
            .await?
            .unwrap();
    app.put(format!("/agreements/{old}/original"))
        .acting_as(&owner)
        .await
        .assert_redirect();

    app.post(format!("/agreements/{old}/copies"))
        .acting_as(&owner)
        .form([("name", "Acme 2026")])
        .await
        .assert_redirect();
    let new = documents::status::list_for_team(team.id)
        .await?
        .into_iter()
        .find(|each| each.title == "Acme 2026")
        .unwrap();
    // (ai) The list tells the checked original from the copy started from it.
    let list = app.get("/agreements").acting_as(&owner).await;
    let list = list.assert_inertia();
    assert_eq!(
        list.prop(&format!("imported.{old}")).and_then(|value| value.as_bool()),
        Some(true)
    );
    let copied: Vec<String> = list
        .prop("agreements")
        .and_then(|value| value.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|each| each["copied_from"].as_str().map(str::to_string))
        .collect();
    assert_eq!(copied, ["Acme 2024 1.0"]);
    app.get(format!("/agreements/{}/edit", new.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("source.source_title", "Acme 2024")
        .equals("source.source_version", "1.0");

    // (ai) Raise the fee in the copy and publish it.
    let latest = documents::status::current_in_team(team.id, new.id).await?.unwrap();
    let mut blocks = documents::status::blocks_at(latest.version_id).await?.unwrap();
    let fees = blocks
        .iter_mut()
        .find(|block| block.heading.as_deref() == Some("Fees"))
        .unwrap();
    fees.content = vec![Span::Text {
        text: "Acme pays $12,000 a month.".into(),
    }];
    documents::ops::revise(team.id, new.id, app::domains::versioning::VersionBump::Build, blocks)
        .await?
        .unwrap();
    let published = documents::ops::publish(team.id, new.id, PublishBump::Major, &owner)
        .await?
        .unwrap()
        .unwrap();

    let comparison = app
        .get(format!("/agreements/{}/comparison", new.id))
        .acting_as(&owner)
        .await;
    let page = comparison.assert_ok().assert_inertia();
    page.component("domains/documents/Comparison")
        .equals("comparison.source_title", "Acme 2024");
    // (ai) One difference: the fee. The new name labels the copy; its title line is the contract's own.
    page.equals("comparison.changes.0.section_id", "imported-5");
    let changes = page.prop("comparison.changes").unwrap().to_string();
    assert!(
        changes.contains(r#"{"change":"removed","text":"$10,000""#)
            && changes.contains(r#"{"change":"added","text":"$12,000""#),
        "{changes}"
    );
    assert!(!changes.contains("2026"), "{changes}");
    // (ai) The previous agreement is unchanged.
    let old_latest = documents::status::current_in_team(team.id, old).await?.unwrap();
    let old_fees = documents::status::blocks_at(old_latest.version_id).await?.unwrap();
    assert!(format!("{old_fees:?}").contains("$10,000"));

    let pdf = app
        .get(format!("/agreements/{}/versions/{}/pdf", new.id, published.version_id))
        .acting_as(&owner)
        .await;
    pdf.assert_ok().assert_header("content-type", "application/pdf");
    assert!(pdf.text().starts_with("%PDF-"));

    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    app.post(format!("/agreements/{old}/copies"))
        .acting_as(&stranger)
        .form([("name", "Mine")])
        .await
        .assert_not_found();
    app.get(format!("/agreements/{}/comparison", new.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}

// (ai) The user tester's sample contracts (fictional parties, 2026-12-24): one agreement as a Word file with real
// auto-numbering, one with typed numbers, a text PDF with a running header and page footer, a two-column PDF, and a
// scan. Each finding from that test is pinned here.
fn fixture(name: &str) -> convert::Converted {
    convert::convert(&std::fs::read(format!("tests/fixtures/imports/{name}")).unwrap()).unwrap()
}

fn flat(blocks: &[Block], out: &mut Vec<(usize, BlockKind, Option<String>, String)>, depth: usize) {
    for block in blocks {
        out.push((depth, block.kind, block.heading.clone(), text(block)));
        flat(&block.children, out, depth + 1);
    }
}

fn outline(converted: &convert::Converted) -> Vec<(usize, BlockKind, Option<String>, String)> {
    let mut out = Vec::new();
    flat(&converted.blocks, &mut out, 0);
    out
}

#[test]
fn the_sample_contracts_convert_cleanly() {
    for name in [
        "kestrel-2025-auto-numbered.docx",
        "kestrel-2025-typed-numbers.docx",
        "kestrel-2025-text.pdf",
        "kestrel-2025-two-column.pdf",
    ] {
        let converted = fixture(name);
        let all = outline(&converted);
        let words: String = all
            .iter()
            .map(|(_, _, heading, text)| format!("{} {text}\n", heading.clone().unwrap_or_default()))
            .collect();

        assert_eq!(
            converted.title.as_deref(),
            Some("Consulting Services Agreement"),
            "{name}: split capitals joined"
        );
        assert!(!words.contains('\u{FB01}'), "{name}: ligatures become plain letters");
        assert!(words.contains("non-exclusive"), "{name}: a line-end hyphen is kept");
        assert!(!words.contains("CONFIDENTIAL"), "{name}: the running header is dropped");
        assert!(
            !all.iter().any(|(_, _, heading, _)| {
                heading.as_deref().is_some_and(|heading| {
                    heading.contains(' ') && heading.chars().next().is_some_and(char::is_lowercase)
                })
            }),
            "{name}: no sentence fragment becomes a heading"
        );
        // (ai) 3.2's lead-in is text, not a heading with a forced full stop.
        assert!(
            all.iter().any(|(_, kind, heading, text)| *kind == BlockKind::Clause
                && heading.is_none()
                && text.ends_with("information that:")),
            "{name}: {all:#?}"
        );
        // (ai) A wrapped sentence in a narrow column stays one sentence ("services described", not "services.described").
        assert!(words.contains("data engineering services described in each"), "{name}");
        // (ai) The signature block closes the contract at the top level, after the last clause, one line per paragraph.
        let witness = all
            .iter()
            .position(|(_, _, _, text)| text.starts_with("IN WITNESS WHEREOF"))
            .unwrap();
        assert!(
            all[witness..]
                .iter()
                .all(|(depth, kind, _, _)| *depth == 0 && *kind == BlockKind::Paragraph),
            "{name}: {all:#?}"
        );
        assert!(
            all[witness..].iter().any(|(_, _, _, text)| text == "Name: Priya Raman"),
            "{name}"
        );
        assert!(blocks::compile(&converted.blocks).is_ok(), "{name}");
    }
}

#[test]
fn a_word_table_stays_a_table() {
    let all = outline(&fixture("kestrel-2025-auto-numbered.docx"));
    assert!(
        all.iter()
            .any(|(_, _, _, text)| text.starts_with("Role | Hourly rate\nPrincipal consultant | $225\n")),
        "{all:#?}"
    );
    // (ai) The two-column signature table is read party by party.
    let names: Vec<&str> = all
        .iter()
        .map(|(_, _, _, text)| text.as_str())
        .filter(|text| text.starts_with("Name:") || text.ends_with("LLC") || text.ends_with("INC."))
        .collect();
    assert_eq!(
        names,
        [
            "HARBOR LINE CONSULTING LLC",
            "Name: Dana Whitcombe",
            "KESTREL ANALYTICS, INC.",
            "Name: Priya Raman"
        ]
    );
}

#[test]
fn a_scan_is_refused_as_having_no_text() {
    let bytes = std::fs::read("tests/fixtures/imports/kestrel-2025-scanned.pdf").unwrap();
    assert_eq!(convert::convert(&bytes), Err(ConvertError::NoText));
}

#[test]
fn the_original_is_read_line_by_line_with_its_margins_marked() {
    for name in ["kestrel-2025-text.pdf", "kestrel-2025-auto-numbered.docx"] {
        let lines = convert::original_lines(&std::fs::read(format!("tests/fixtures/imports/{name}")).unwrap()).unwrap();
        let body: Vec<&str> = lines
            .iter()
            .filter(|line| !line.margin)
            .map(|line| line.text.as_str())
            .collect();
        assert!(
            body.iter().any(|line| line.contains("statement of work")),
            "{name}: {body:#?}"
        );
        assert!(body.iter().any(|line| line.contains("$225")), "{name}: {body:#?}");
        // (ai) Only the PDF sample has a footer.
        assert_eq!(
            lines.iter().any(|line| line.margin),
            name.ends_with(".pdf"),
            "{name}: {lines:#?}"
        );
    }
}

#[laravel::test]
async fn the_original_shows_beside_its_conversion_for_the_team_only(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    teams::ops::create_team(&mut owner, "Studio", true).await?;
    let stranger = User::factory().create().await?;

    for (name, shown) in [
        ("kestrel-2025-text.pdf", true),
        ("kestrel-2025-auto-numbered.docx", false),
    ] {
        let bytes = std::fs::read(format!("tests/fixtures/imports/{name}"))?;
        let response = app
            .post("/imports")
            .acting_as(&owner)
            .attach("file", Attachment::from_data(bytes, name))
            .await;
        let edit = response.header("location").unwrap().to_string();
        let agreement = edit.trim_end_matches("/edit");
        let view = app.get(format!("{agreement}/original/view")).acting_as(&owner).await;
        if shown {
            view.assert_ok()
                .assert_header("content-disposition", "inline")
                .assert_header("content-type", "application/pdf");
        } else {
            view.assert_not_found();
        }
        app.get(format!("{agreement}/original/lines"))
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_see("statement of work");
        for page in ["view", "lines"] {
            app.get(format!("{agreement}/original/{page}"))
                .acting_as(&stranger)
                .await
                .assert_not_found();
        }
    }

    Ok(())
}

// (ai) JJ, 2026-12-24: a PDF's bullets were run together into one paragraph. One sample draws its bullets as shapes
// (as a browser does), the other types them: "•", "o", "–" and a plain "-".
#[test]
fn a_pdfs_bullets_stay_separate_and_change_no_clause_numbers() {
    let item = |text: &str| (2, BlockKind::Paragraph, None, text.to_string());
    for name in ["bullets-drawn.pdf", "bullets-typed.pdf"] {
        let all = outline(&fixture(name));
        let first = all.iter().position(|(_, _, _, text)| text.starts_with('•')).unwrap();
        assert_eq!(
            all[first..first + 6],
            [
                item(
                    "• data engineering and pipeline work for the reporting platform, including any migration of the existing systems to the new platform;"
                ),
                item("• weekly status meetings"),
                item("– agenda sent the day before"),
                item("– notes sent after"),
                item("• Documentation"),
                item("These services may be changed by written agreement."),
            ],
            "{name}"
        );
        // (ai) 1.2 follows the list as the second clause of section 1.
        assert_eq!(all[first + 6].0, 1, "{name}");
        assert_eq!(all[first + 6].1, BlockKind::Clause, "{name}");
        assert!(
            all.iter()
                .any(|(depth, _, _, text)| *depth == 1 && text == "• travel costs"),
            "{name}: {all:#?}"
        );

        let lines = convert::original_lines(&std::fs::read(format!("tests/fixtures/imports/{name}")).unwrap()).unwrap();
        assert!(lines.iter().any(|line| line.text == "– notes sent after"), "{name}");
    }

    let typed = outline(&fixture("bullets-typed.pdf"));
    assert!(typed.iter().any(|(_, _, _, text)| text == "• taxis"), "{typed:#?}");
    // (ai) A dash inside a sentence isn't a bullet, wherever the line wraps.
    assert!(typed.iter().any(|(_, _, heading, text)| {
        heading.as_deref() == Some("Term") && text.contains("one year – a period") && text.ends_with("was signed.")
    }));
}
