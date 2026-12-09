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
        .equals("printout.title", "Acme NDA")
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
        .assert_download("Acme NDA, version 1.0.pdf");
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
        .equals("verify.matches.0.title", "Acme NDA");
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
