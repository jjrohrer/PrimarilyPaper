//! (ai) The seal chain must be exactly what `printf '%s\n%s\n%s\n' PREVIOUS KEY TIME | shasum -a 256` gives, so anyone
//! can redo it from a printed copy. These values were computed with shasum.

use app::domains::signing::seals;

#[test]
fn the_seal_chain_matches_shasum() {
    let text = "cfebec3c3fe4b139b7979f4a3c8802dc2af64fd054204937ae698d0623b2dd8b";
    let chain = seals::chain(
        text,
        &[
            ("sam@piedpiper.example", "2027-01-06T14:02:00Z"),
            ("Alex@Globex.example", "2027-01-06T16:47:00Z"),
        ],
    );

    assert_eq!(
        chain[0].0,
        "1a1e5c0ce1aac906d2bd88c29015671e546a2f886b0a5409c2c8298759d9e2ce"
    );
    assert_eq!(
        chain[0].1,
        "115d9e4b390329c88a8473525759e9541547bef0b273b2e63022fd04008cefee"
    );
    assert_eq!(
        chain[1].0, "d72d949bd24df1a13f3019db17e0f821eb13764fa4a14fa670b2b00145dcdd38",
        "emails are lowercased"
    );
    assert_eq!(
        chain[1].1,
        "54cd5866010dde84399cc4b9b7b15b5687aae770cf0e9463ab5f491b495d143a"
    );
}

#[test]
fn a_cover_page_party_reads_as_a_short_name() {
    use app::domains::signing::short_name;
    assert_eq!(
        short_name("Lumen Labs, Inc., a Delaware corporation (the Company)"),
        "Lumen Labs, Inc."
    );
    assert_eq!(short_name("Sam Ortiz (Employee)"), "Sam Ortiz");
    assert_eq!(short_name("Globex"), "Globex");
    assert_eq!(
        short_name("  Acme LLC, an Oregon limited liability company "),
        "Acme LLC"
    );
}

#[test]
fn only_a_cover_page_that_says_so_names_a_person() {
    use app::domains::signing::describes_a_person;
    assert!(describes_a_person("Sam Ortiz (Employee)"));
    assert!(describes_a_person("Jo Lee, an individual"));
    assert!(!describes_a_person("Globex"));
    assert!(!describes_a_person(
        "Lumen Labs, Inc., a Delaware corporation (the Company)"
    ));
}
