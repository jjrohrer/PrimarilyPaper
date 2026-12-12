//! (ai) Word diffs treat punctuation as its own token (lawyer round 4, item 11), so adding a clause after a word
//! shows only what was added.

use app::domains::documents::diff::{self, Change};

#[test]
fn punctuation_added_after_a_word_is_shown_as_added_not_the_word_retyped() {
    let words = diff::words(
        "General job advertisements are not solicitation.",
        "General job advertisements, and hiring anyone who responds to them, are not solicitation.",
    );
    let shown: Vec<(Change, &str, bool)> = words
        .iter()
        .map(|word| (word.change, word.text.as_str(), word.space_before))
        .collect();
    assert_eq!(
        shown,
        vec![
            (Change::Same, "General job advertisements", true),
            (Change::Added, ", and hiring anyone who responds to them,", false),
            (Change::Same, "are not solicitation.", true),
        ]
    );
    assert_eq!(
        diff::text_of(&words, |change| change != Change::Removed),
        "General job advertisements, and hiring anyone who responds to them, are not solicitation."
    );
}

#[test]
fn a_straight_apostrophe_matches_a_curly_one() {
    let words = diff::words("Each party\u{2019}s obligations.", "Each party's obligations.");
    assert!(words.iter().all(|word| word.change == Change::Same), "{words:?}");
}
