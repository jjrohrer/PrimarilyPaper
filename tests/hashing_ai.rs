use app::domains::hashing;

#[test]
fn the_hash_matches_shasum_on_the_canonical_text() {
    assert_eq!(
        hashing::sha256(&hashing::canonical("abc")),
        "edeaaff3f1774ad2888673770c6d64097e391bc362d7d6fb34982ddf0efd18cb"
    );
}

#[test]
fn canonical_text_ignores_line_endings_trailing_spaces_and_unicode_form() {
    let composed = "Caf\u{e9} terms\n";
    let decomposed_with_windows_endings = "Cafe\u{301} terms  \r\n\r\n";

    assert_eq!(hashing::canonical(decomposed_with_windows_endings), composed);
}

#[test]
fn randomart_matches_ssh_keygen_for_the_same_digest() {
    // (ai) Digest and art taken from `ssh-keygen -lv -E sha256` on a freshly generated ed25519 key.
    let digest = "445344e24efba6d8fa0b89fdac35664c192caa4e1a439eb7ef5447886ce7c5cd";
    let expected_rows = [
        "|        +++      |",
        "|    . .+ooo      |",
        "|     +.o*+ E     |",
        "|    ..o=o+       |",
        "| .  .  oS.       |",
        "|o .. o.+..       |",
        "|ooo...+ * o      |",
        "| *. o  X +       |",
        "|. ..oo++B.       |",
    ];

    let art = hashing::randomart(digest, "CONTRACT");
    let rows: Vec<&str> = art.lines().skip(1).take(9).collect();

    assert_eq!(rows, expected_rows);
    assert_eq!(art.lines().last(), Some("+----[SHA256]-----+"));
}

#[test]
fn each_swatch_is_coloured_by_its_own_first_six_characters() {
    let fingerprint = hashing::fingerprint("445344e24efba6d8fa0b89fdac35664c192caa4e1a439eb7ef5447886ce7c5cd");

    assert_eq!(fingerprint.swatches.len(), 8);
    assert_eq!(fingerprint.swatches[0].hex, "445344e2");
    assert_eq!(fingerprint.swatches[0].color, "#445344");
}

#[test]
fn a_heading_with_its_own_punctuation_gets_no_full_stop() {
    use app::domains::documents::blocks::titled;
    assert_eq!(titled("Fees"), "Fees.");
    assert_eq!(titled("Fees:"), "Fees:");
    assert_eq!(titled("Who pays?"), "Who pays?");
}
