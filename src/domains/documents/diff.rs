//! (ai) Word-level differences between two versions of a clause's text, for showing a rewording the way a
//! person reads it: kept words, removed words, added words. Where both happen at one spot, the removed words come
//! first, the way a marked-up draft reads.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    Same,
    Added,
    Removed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WordChangeDto {
    pub change: Change,
    pub text: String,
    /// (ai) Whether a space comes before this run: false where it starts with punctuation that hugs the word before
    /// ("advertisements" then ", and hiring…").
    pub space_before: bool,
}

/// (ai) An amount or a decimal ("$10,000", "1.5%", "2.1") is one word: a changed fee reads as one amount for another,
/// not as "$", an old number, a new one and ",000".
///
/// Words and punctuation as separate tokens, each knowing whether a space came before it, so a comma added
/// after a word is shown as just the comma, not the word struck out and retyped (lawyer round 4, item 11).
static TOKEN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"[$€£]\d+(?:[.,]\d+)*%?|\d+(?:[.,]\d+)+%?|\d+%|[\p{L}\p{N}_’'-]+|[^\s\p{L}\p{N}]")
        .expect("(ai) valid pattern")
});

fn tokens(text: &str) -> Vec<(&str, bool)> {
    let mut previous_end = 0;
    TOKEN
        .find_iter(text)
        .map(|found| {
            let spaced = found.start() > previous_end || previous_end == 0;
            previous_end = found.end();
            (found.as_str(), spaced)
        })
        .collect()
}

/// (ai) The text a list of changes reads as, keeping only the runs `keep` wants, spaced as written.
pub fn text_of(words: &[WordChangeDto], keep: impl Fn(Change) -> bool) -> String {
    let mut out = String::new();
    for word in words.iter().filter(|word| keep(word.change)) {
        if !out.is_empty() && word.space_before {
            out.push(' ');
        }
        out.push_str(&word.text);
    }
    out
}

/// (ai) Curly and straight quotes count as the same: lawyers type straight ones, the standards use curly, and that
/// alone isn't a change worth flagging.
fn same(a: &str, b: &str) -> bool {
    let plain = |text: &str| {
        text.replace(['\u{2019}', '\u{2018}'], "'")
            .replace(['\u{201c}', '\u{201d}'], "\"")
    };
    a == b || plain(a) == plain(b)
}

pub fn words(older: &str, newer: &str) -> Vec<WordChangeDto> {
    let old = tokens(older);
    let new = tokens(newer);
    let mut longest = vec![vec![0usize; new.len() + 1]; old.len() + 1];

    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            longest[i][j] = if same(old[i].0, new[j].0) {
                longest[i + 1][j + 1] + 1
            } else {
                longest[i + 1][j].max(longest[i][j + 1])
            };
        }
    }

    let mut changes: Vec<WordChangeDto> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        let (change, (word, spaced)) = if i < old.len() && j < new.len() && same(old[i].0, new[j].0) {
            i += 1;
            j += 1;
            (Change::Same, new[j - 1])
        } else if i < old.len() && (j == new.len() || longest[i + 1][j] >= longest[i][j + 1]) {
            i += 1;
            (Change::Removed, old[i - 1])
        } else {
            j += 1;
            (Change::Added, new[j - 1])
        };

        match changes.last_mut() {
            Some(last) if last.change == change => {
                if spaced {
                    last.text.push(' ');
                }
                last.text.push_str(word);
            }
            _ => changes.push(WordChangeDto {
                change,
                text: word.to_string(),
                space_before: spaced,
            }),
        }
    }

    changes
}
