use app::domains::hashing;
use laravel::testing::prelude::*;

// (ai) The verified badge rehashes `fingerprint.text` in the browser with its own copy of `hashing::canonical`
// (resources/js/ui/canonical.ts). These pin what the two must agree on.

#[test]
fn canonical_text_is_lf_nfc_trimmed_with_one_final_newline() {
    assert_eq!(hashing::canonical("a  \r\nb\t\r\n\n\n"), "a\nb\n");
    assert_eq!(hashing::canonical("Cafe\u{301}"), "Caf\u{e9}\n");
}

#[laravel::test]
async fn the_home_page_fingerprint_carries_the_text_it_was_made_from(app: Application) {
    let clause = "Each party will keep the other party's Confidential Information confidential.\n";
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("fingerprint.text", clause)
        .equals("fingerprint.hash", hashing::sha256(clause));
}
