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
}

pub fn words(older: &str, newer: &str) -> Vec<WordChangeDto> {
    let old: Vec<&str> = older.split_whitespace().collect();
    let new: Vec<&str> = newer.split_whitespace().collect();
    let mut longest = vec![vec![0usize; new.len() + 1]; old.len() + 1];

    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            longest[i][j] = if old[i] == new[j] {
                longest[i + 1][j + 1] + 1
            } else {
                longest[i + 1][j].max(longest[i][j + 1])
            };
        }
    }

    let mut changes: Vec<WordChangeDto> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        let (change, word) = if i < old.len() && j < new.len() && old[i] == new[j] {
            i += 1;
            j += 1;
            (Change::Same, old[i - 1])
        } else if i < old.len() && (j == new.len() || longest[i + 1][j] >= longest[i][j + 1]) {
            i += 1;
            (Change::Removed, old[i - 1])
        } else {
            j += 1;
            (Change::Added, new[j - 1])
        };

        match changes.last_mut() {
            Some(last) if last.change == change => {
                last.text.push(' ');
                last.text.push_str(word);
            }
            _ => changes.push(WordChangeDto {
                change,
                text: word.to_string(),
            }),
        }
    }

    changes
}
