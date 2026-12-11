//! (ai) Copies anyone can check: a published version's printout and exact text, and the public verify page.

use app::domains::documents::{self, DocumentKind};
use app::domains::versioning::PublishBump;
use app::domains::{hashing, teams};
use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn a_published_version_prints_with_its_fingerprint_and_anyone_can_check_it(
    app: Application,
) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Team", true).await?;
    let draft = documents::ops::create(
        &owner,
        team.id,
        DocumentKind::Agreement,
        "Acme NDA",
        app::seeders::sample_blocks(),
    )
    .await?;
    let base = format!("/agreements/{}/versions", draft.id);

    // (ai) Drafts don't print: only a published version has a fingerprint anyone can look up.
    app.get(format!("{base}/{}/printout", draft.version_id))
        .acting_as(&owner)
        .await
        .assert_not_found();

    let published = documents::ops::publish(team.id, draft.id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    let hash = published.content_hash.clone();
    let printout = format!("{base}/{}/printout", published.version_id);
    let page = app.get(&printout).acting_as(&owner).await;
    let page = page.assert_inertia();
    let page = page
        .component("domains/verification/Printout")
        // (ai) A version is titled by its own text's title line, not the agreement's current name.
        .equals("printout.title", "Sample Mutual NDA Rider")
        .equals("printout.version", "1.0")
        .equals("printout.fingerprint.hash", hash.as_str());
    assert!(
        page.prop("printout.verify_url")
            .and_then(|url| url.as_str())
            .is_some_and(|url| url.ends_with(&format!("/verify/{hash}")))
    );
    assert!(
        page.prop("printout.qr")
            .and_then(|svg| svg.as_str())
            .is_some_and(|svg| svg.contains("<svg"))
    );
    // (ai) The verified badge rehashes this text in the browser: it must hash to the recorded fingerprint.
    assert!(
        page.prop("printout.fingerprint.text")
            .and_then(|text| text.as_str())
            .is_some_and(|text| hashing::sha256(&hashing::canonical(text)) == hash)
    );

    let text = app
        .get(format!("{base}/{}/text", published.version_id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .text();
    assert_eq!(hashing::sha256(&text), hash, "the download is exactly what is hashed");

    // (ai) The PDF made on the server carries the exact text inside it, and states its fingerprint.
    let pdf_url = format!("{base}/{}/pdf", published.version_id);
    page.equals("printout.pdf_url", pdf_url.as_str());
    let pdf = app.get(&pdf_url).acting_as(&owner).await;
    pdf.assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_download("Sample Mutual NDA Rider, version 1.0.pdf");
    let pdf = pdf.text();
    assert!(pdf.starts_with("%PDF-"));
    assert!(pdf.contains("/EmbeddedFile"));
    assert!(
        pdf.contains(text.as_str()),
        "the attached text is the hashed text, uncompressed"
    );
    assert!(pdf.contains(&format!("sha256:{hash}")));
    app.get("/verify/check_pdf.py")
        .await
        .assert_ok()
        .assert_see("Check a PrincipallyPaper PDF");

    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    app.get(&printout).acting_as(&stranger).await.assert_not_found();
    app.get(&pdf_url).acting_as(&stranger).await.assert_not_found();

    // (ai) The verify page is public: it names the version, but never shows its text. A title can name a person or a
    // deal, so only the agreement's team (and the people asked to sign) see it; anyone else sees just the version.
    let verify = app.get(format!("/verify/{}", hash.to_uppercase())).await;
    let verify = verify.assert_inertia();
    verify
        .component("domains/verification/Verify")
        .equals("verify.well_formed", true)
        .equals("verify.matches.0.title", json!(null))
        .equals("verify.matches.0.published_at", json!(null))
        .equals("verify.matches.0.version", "1.0")
        .has_count("verify.matches.0.signatures", 0);
    app.get(format!("/verify/{hash}"))
        .acting_as(&stranger)
        .await
        .assert_inertia()
        .equals("verify.matches.0.title", json!(null));
    app.get(format!("/verify/{hash}"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("verify.matches.0.title", "Sample Mutual NDA Rider");
    let everything = verify.prop("verify").unwrap().to_string();
    assert!(
        !everything.contains("machine learning model"),
        "no agreement text on the verify page"
    );

    app.get(format!("/verify/{}", "0".repeat(64)))
        .await
        .assert_inertia()
        .has_count("verify.matches", 0);
    app.get("/verify/not-a-hash")
        .await
        .assert_inertia()
        .equals("verify.well_formed", false);
    app.get("/verify").await.assert_inertia().equals("verify", json!(null));

    Ok(())
}

#[test]
fn every_view_of_the_text_uses_the_same_changes_introduction() {
    // (ai) The hashed text introduces the Changes with this sentence; the web views must print the same words.
    let web = include_str!("../resources/js/ui/ClauseText.tsx");
    assert!(web.contains(&format!("'{}'", app::domains::documents::blocks::CHANGES_INTRO)));
}

#[laravel::test]
async fn the_verify_page_knows_every_pdf_file_the_app_issued(app: Application) -> laravel::Result<()> {
    // (ai) A PDF can draw an "8" where its text says "5"; only the file's own bytes vouch for what the pages look
    // like. Every PDF the app hands out is recorded by its SHA-256, and the same printout always renders the same
    // bytes.
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Team", true).await?;
    let draft = documents::ops::create(
        &owner,
        team.id,
        DocumentKind::Agreement,
        "Acme NDA",
        app::seeders::sample_blocks(),
    )
    .await?;
    let published = documents::ops::publish(team.id, draft.id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    let printout = app::domains::verification::status::printout(team.id, draft.id, published.version_id)
        .await?
        .unwrap();
    let file_sha = hashing::sha256_bytes(&app::domains::verification::pdf::render(&printout)?);
    let lookup = format!("/verify/pdf/{file_sha}");

    app.get(&lookup).await.assert_ok().assert_json_path("issued", false);
    app.get(format!(
        "/agreements/{}/versions/{}/pdf",
        draft.id, published.version_id
    ))
    .acting_as(&owner)
    .await
    .assert_ok();
    app.get(&lookup)
        .await
        .assert_ok()
        .assert_json_path("issued", true)
        .assert_json_path("version", "1.0")
        .assert_json_path("signed", false);
    app.get(format!("/verify/pdf/{}", "0".repeat(64)))
        .await
        .assert_json_path("issued", false);

    Ok(())
}

#[laravel::test]
async fn the_checker_reads_an_unsigned_pdf_as_genuine_and_it_states_its_size(_app: Application) -> laravel::Result<()> {
    // (ai) An unsigned copy has no signature page, so the checker must stop at "About this copy": once it didn't, and
    // reported the About page as words the pages add.
    check_rendered(app::seeders::sample_blocks()).await
}

#[laravel::test]
async fn part_labels_and_changed_by_notes_are_layout_the_checker_skips(_app: Application) -> laravel::Result<()> {
    // (ai) "COVER PAGE", "CHANGES", "TERMS" and "CHANGED BY CHANGE 1" mark the agreement's parts in the PDF; they
    // aren't signed words, so the checker must still read the pages as exactly the signed text.
    let blocks: Vec<app::domains::documents::blocks::Block> = serde_json::from_value(json!([
        { "id": "title", "kind": "title", "content": [{ "type": "text", "text": "Acme NDA" }] },
        { "id": "cover-party-1", "kind": "field", "heading": "Party 1", "content": [{ "type": "text", "text": "Acme, Inc." }] },
        { "id": "use", "kind": "clause", "heading": "Use", "content": [{ "type": "text", "text": "Each party keeps the other's information secret." }] },
        { "id": "term", "kind": "clause", "heading": "Term", "content": [{ "type": "text", "text": "This lasts a year." }] }
    ]))
    .unwrap();
    let blocks = app::domains::documents::edits::apply(
        &blocks,
        &app::domains::documents::edits::Edit::AddChange {
            section_id: "change-1".into(),
            target: "term".into(),
            effect: app::domains::documents::blocks::Effect::Replaces,
            content: vec![app::domains::documents::blocks::Span::Text {
                text: "This lasts two years.".into(),
            }],
        },
    )
    .unwrap();
    check_rendered(blocks).await
}

#[test]
fn the_checker_reads_glyph_codes_that_are_parentheses() {
    // (ai) A PDF literal string may hold balanced parentheses unescaped. In a tester's signed CSA the glyphs for "T"
    // and "h" were codes 0x28 and 0x29, written "(\000(\000))"; the checker ended the string at the first ")", read
    // "Third-Party" as "T", and an untouched signed copy verified as "Modified". These are that file's exact bytes.
    let script = r#"
import sys
sys.path.insert(0, "resources/checker")
import check_pdf as c
body = rb"/f1 10.5 Tf 1 0 0 -1 127.7 505.3 Tm[(\000(\000))4(\000\021\000\017)12(\000\r)]TJ"
tokens = c.strings(body)
assert tokens == [rb"(\000(\000))", rb"(\000\021\000\017)", rb"(\000\r)"], tokens
assert c.literal(tokens[0]) == bytes([0, 0x28, 0, 0x29]), c.literal(tokens[0])
assert c.named_string(rb"<< /Type /Filespec /F (a (b).txt) >>", b"F") == rb"(a (b).txt)"
assert c.strings(rb"<< /K <00ff> >>") == [rb"<00ff>"]
print("ok")
"#;
    let run = std::process::Command::new("python3")
        .arg("-c")
        .arg(script)
        .output()
        .expect("(ai) python3 runs the checker");
    assert!(
        run.status.success() && String::from_utf8_lossy(&run.stdout).contains("ok"),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

async fn check_rendered(blocks: Vec<app::domains::documents::blocks::Block>) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Team", true).await?;
    let draft = documents::ops::create(&owner, team.id, DocumentKind::Agreement, "Acme NDA", blocks).await?;
    let published = documents::ops::publish(team.id, draft.id, PublishBump::Minor, &owner)
        .await?
        .unwrap()
        .unwrap();
    let printout = app::domains::verification::status::printout(team.id, draft.id, published.version_id)
        .await?
        .unwrap();
    let bytes = app::domains::verification::pdf::render(&printout)?;
    let path = std::env::temp_dir().join(format!("unsigned-{}.pdf", draft.id));
    std::fs::write(&path, &bytes).unwrap();

    let run = std::process::Command::new("python3")
        .arg("-I")
        .arg("resources/checker/check_pdf.py")
        .arg(&path)
        .output()
        .expect("(ai) python3 runs the checker");
    let _ = std::fs::remove_file(&path);
    let said = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{said}");
    assert!(said.contains("says the same words"), "{said}");
    assert!(
        said.contains(&format!(
            "Its size: {} bytes",
            app::domains::verification::pdf::grouped(bytes.len())
        )),
        "{said}"
    );

    Ok(())
}
