//! (ai) The verify page's diagnosis: which published version a copy is, which part of it differs, and who may see
//! the words. Only the title and part fingerprints are sent; these tests send what the browser would.

use app::domains::documents::blocks::{self, TextParts};
use app::domains::documents::{self, DocumentKind};
use app::domains::versioning::PublishBump;
use app::domains::{hashing, teams, verification};
use app::models::User;
use laravel::testing::prelude::*;

fn query(text: &str) -> String {
    let parts = blocks::parts(text);
    let encode = |value: &str| {
        value
            .replace('%', "%25")
            .replace(' ', "%20")
            .replace('&', "%26")
            .replace('#', "%23")
    };
    format!(
        "/verify/diagnose?title={}&full={}&cover={}&changes={}&terms={}&credit={}",
        encode(&parts.title),
        hashing::sha256(text),
        TextParts::hash(&parts.cover),
        TextParts::hash(&parts.changes),
        TextParts::hash(&parts.terms),
        TextParts::hash(&parts.credit),
    )
}

#[laravel::test]
async fn a_copy_is_genuine_altered_in_one_part_or_unknown(app: Application) -> laravel::Result<()> {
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
    let text = verification::status::printout(team.id, draft.id, published.version_id)
        .await?
        .unwrap()
        .canonical_text;
    let parts = blocks::parts(&text);
    assert!(!parts.cover.is_empty() && !parts.terms.is_empty(), "{parts:?}");

    app.get(query(&text))
        .await
        .assert_ok()
        .assert_json_path("verdict", "genuine")
        .assert_json_path("matched_version", "1.0")
        .assert_json_path("party", false)
        .assert_json_path("compare_text", serde_json::Value::Null);

    // (ai) A Cover Page word changed, fingerprints redone: altered, and only in the Cover Page.
    let cover_word = parts.cover.split_whitespace().last().unwrap().to_string();
    let forged_cover = text.replacen(&parts.cover, &parts.cover.replacen(&cover_word, "Forged", 1), 1);
    app.get(query(&forged_cover))
        .await
        .assert_json_path("verdict", "altered")
        .assert_json_path("differs", serde_json::json!(["cover"]));

    // (ai) A word in the Standard Terms: altered in the terms.
    let terms_word = parts.terms.split_whitespace().nth(3).unwrap().to_string();
    let forged_terms = text.replacen(&parts.terms, &parts.terms.replacen(&terms_word, "never", 1), 1);
    app.get(query(&forged_terms))
        .await
        .assert_json_path("verdict", "altered")
        .assert_json_path("differs", serde_json::json!(["terms"]));

    // (ai) A party to it sees the published words to compare; nobody else does.
    app.get(query(&forged_terms))
        .acting_as(&owner)
        .await
        .assert_json_path("party", true)
        .assert_json_path("compare_text", text.as_str());
    let stranger = User::factory().create().await?;
    app.get(query(&forged_terms))
        .acting_as(&stranger)
        .await
        .assert_json_path("party", false)
        .assert_json_path("compare_text", serde_json::Value::Null);

    // (ai) Another title altogether: nothing to compare with.
    let retitled = text.replacen(&format!("# {}", parts.title), "# Something else", 1);
    assert_ne!(retitled, text);
    app.get(query(&retitled)).await.assert_json_path("verdict", "unknown");

    Ok(())
}

#[test]
fn a_pdf_states_its_own_size_in_bytes() {
    assert_eq!(verification::pdf::grouped(1_234_567), "1,234,567");
    assert_eq!(verification::pdf::grouped(999), "999");
}
