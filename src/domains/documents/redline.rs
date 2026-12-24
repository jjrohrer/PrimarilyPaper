//! (ai) A redline: the newer agreement in full, in its own order, with every word added or removed since the older one
//! marked, and removed sections shown where they used to be. Unlike `changes`, it compares the text as it reads, so a
//! cross-reference that now says another number is marked too: the person receiving it reads the page, not the app.

use std::collections::{HashMap, HashSet};

use super::blocks::{self, Block, BlockKind, CompiledDto, Effect, SectionDto, table_rows, titled};
use super::changes;
use super::diff::{self, Change, WordChangeDto};

#[derive(Clone, Debug, PartialEq)]
pub struct MarkedSectionDto {
    pub kind: BlockKind,
    pub depth: usize,
    /// (ai) The number it has now; a removed section's old one.
    pub label: Option<String>,
    /// (ai) The whole section is new (`Added`) or gone (`Removed`).
    pub whole: Change,
    /// (ai) Where it was, when it moved ("Section 4").
    pub moved_from: Option<String>,
    pub heading: Vec<WordChangeDto>,
    pub words: Vec<WordChangeDto>,
    /// (ai) A table's rows of cells; `words` is empty then.
    pub rows: Vec<Vec<Vec<WordChangeDto>>>,
}

impl MarkedSectionDto {
    pub fn changed(&self) -> bool {
        let marked = |words: &[WordChangeDto]| words.iter().any(|word| word.change != Change::Same);
        self.whole != Change::Same
            || self.moved_from.is_some()
            || marked(&self.heading)
            || marked(&self.words)
            || self.rows.iter().flatten().any(|cell| marked(cell))
    }
}

pub fn between(older: &[Block], newer: &[Block]) -> Vec<MarkedSectionDto> {
    let (Ok(old), Ok(new)) = (blocks::compile(older), blocks::compile(newer)) else {
        return Vec::new();
    };
    let moved = changes::moved(older, newer);
    let kept: HashSet<&str> = new.sections.iter().map(|section| section.id.as_str()).collect();
    // (ai) Each removed section follows whatever it used to follow; ones that opened the document come first.
    let mut gone: HashMap<Option<&str>, Vec<&SectionDto>> = HashMap::new();
    let mut before: Option<&str> = None;
    for section in &old.sections {
        if kept.contains(section.id.as_str()) {
            before = Some(&section.id);
        } else {
            gone.entry(before).or_default().push(section);
        }
    }

    let mut marked = Vec::new();
    let removed = |at: Option<&str>, marked: &mut Vec<MarkedSectionDto>| {
        for section in gone.get(&at).into_iter().flatten() {
            marked.push(mark(Some(section), None, None));
        }
    };
    removed(None, &mut marked);
    for section in &new.sections {
        let was = find(&old, &section.id);
        let from = was
            .filter(|_| moved.contains(&section.id))
            .map(|was| was.reference.clone().unwrap_or_else(|| "elsewhere".to_string()));
        marked.push(mark(was, Some(section), from));
        removed(Some(&section.id), &mut marked);
    }

    marked
}

fn find<'a>(compiled: &'a CompiledDto, id: &str) -> Option<&'a SectionDto> {
    compiled.sections.iter().find(|section| section.id == id)
}

fn mark(was: Option<&SectionDto>, now: Option<&SectionDto>, moved_from: Option<String>) -> MarkedSectionDto {
    let shown = now.or(was).expect("(ai) a section is in one version or the other");
    let heading = |section: Option<&SectionDto>| {
        section
            .and_then(|section| section.heading.as_deref())
            .map(titled)
            .unwrap_or_default()
    };
    let table = shown.kind == BlockKind::Table;
    let text = |section: Option<&SectionDto>| section.map(words_of).unwrap_or_default();

    MarkedSectionDto {
        kind: shown.kind,
        depth: shown.depth,
        label: shown.label.clone(),
        whole: match (was, now) {
            (None, _) => Change::Added,
            (_, None) => Change::Removed,
            _ => Change::Same,
        },
        moved_from,
        heading: diff::words(&heading(was), &heading(now)),
        words: if table {
            Vec::new()
        } else {
            diff::words(&text(was), &text(now))
        },
        rows: if table {
            let rows = |section: Option<&SectionDto>| section.map(|each| table_rows(&each.text)).unwrap_or_default();
            table_changes(&rows(was), &rows(now))
        } else {
            Vec::new()
        },
    }
}

/// (ai) A section's text, with what a Change does to which section in front ("(replaces Section 2)").
fn words_of(section: &SectionDto) -> String {
    match &section.amends {
        Some(amends) => {
            let effect = match amends.effect {
                Effect::Replaces => "replaces",
                Effect::AddsTo => "adds to",
                Effect::Removes => "removes",
            };
            format!("({effect} {}). {}", amends.reference, section.text)
        }
        None => section.text.clone(),
    }
}

/// (ai) Rows are matched by their first cell (the role in a fee schedule), so a new rate is marked in its own cell and a
/// new role as a new row. A table with a different number of columns is shown as the old one removed, then the new one.
fn table_changes(older: &[Vec<String>], newer: &[Vec<String>]) -> Vec<Vec<Vec<WordChangeDto>>> {
    let columns = |rows: &[Vec<String>]| rows.first().map_or(0, Vec::len);
    let width = columns(older).max(columns(newer));
    let comparable = columns(older) == columns(newer);
    let alike = |a: &[String], b: &[String]| comparable && (a == b || (!a[0].is_empty() && a[0] == b[0]));
    let mut longest = vec![vec![0usize; newer.len() + 1]; older.len() + 1];
    for i in (0..older.len()).rev() {
        for j in (0..newer.len()).rev() {
            longest[i][j] = if alike(&older[i], &newer[j]) {
                longest[i + 1][j + 1] + 1
            } else {
                longest[i + 1][j].max(longest[i][j + 1])
            };
        }
    }

    let blank = vec![String::new(); width];
    let row = |was: &[String], now: &[String]| -> Vec<Vec<WordChangeDto>> {
        (0..width)
            .map(|at| {
                diff::words(
                    was.get(at).map_or("", String::as_str),
                    now.get(at).map_or("", String::as_str),
                )
            })
            .collect()
    };
    let (mut i, mut j, mut rows) = (0, 0, Vec::new());
    while i < older.len() || j < newer.len() {
        if i < older.len() && j < newer.len() && alike(&older[i], &newer[j]) {
            rows.push(row(&older[i], &newer[j]));
            i += 1;
            j += 1;
        } else if i < older.len() && (j == newer.len() || longest[i + 1][j] >= longest[i][j + 1]) {
            rows.push(row(&older[i], &blank));
            i += 1;
        } else {
            rows.push(row(&blank, &newer[j]));
            j += 1;
        }
    }

    rows
}
