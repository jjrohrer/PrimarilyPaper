//! (ai) Net changes between two versions of a document, section by section: what a reader of the published version
//! needs to know, however many drafts it took. Sections are matched by block id and compared as stored, so a
//! reference that merely renumbers is not a rewording, and sections that only shifted because something was inserted
//! or removed around them are not moves: per parent, the longest run still in the same order stays put.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use super::blocks::{self, Block, BlockKind, CompiledDto, Effect, Span};
use super::diff::{self, WordChangeDto};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Added,
    Removed,
    Reworded,
    Moved,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NetChangeDto {
    pub kind: ChangeKind,
    pub section_id: String,
    /// (ai) How the section was cited before the change ("Section 2.1"), when it existed.
    pub before: Option<String>,
    /// (ai) How it is cited after, when it still exists.
    pub after: Option<String>,
    pub words: Vec<WordChangeDto>,
}

/// (ai) The sections in both versions that sit somewhere else in the newer one.
pub(super) fn moved(older: &[Block], newer: &[Block]) -> HashSet<String> {
    moved_ids(older, newer, &placed(older), &placed(newer))
}

struct Placed<'a> {
    block: &'a Block,
    parent: Option<String>,
}

pub fn between(older: &[Block], newer: &[Block]) -> Vec<NetChangeDto> {
    let (Ok(old_compiled), Ok(new_compiled)) = (blocks::compile(older), blocks::compile(newer)) else {
        return Vec::new();
    };
    let old = placed(older);
    let new = placed(newer);
    let moved = moved_ids(older, newer, &old, &new);
    let mut changes = Vec::new();

    for section in &new_compiled.sections {
        let id = section.id.as_str();
        let now = &new[id];
        let Some(was) = old.get(id) else {
            // (ai) The whole text, as inserted: an added clause is the biggest change a version can make. A new
            // Change that replaces a section is redlined against that section instead (lawyer round 4, item 5).
            let replaced = now
                .block
                .amends
                .as_ref()
                .filter(|amends| amends.effect == blocks::Effect::Replaces)
                .and_then(|amends| new_compiled.find(&amends.target))
                .map(|target| target.text.clone())
                .unwrap_or_default();
            let words = diff::words(&replaced, &text(now.block, &new_compiled, false));
            changes.push(change(ChangeKind::Added, id, None, cite(&new_compiled, id), words));
            continue;
        };
        let retargeted = was.block.amends != now.block.amends;
        if was.block.content != now.block.content || was.block.heading != now.block.heading || retargeted {
            // (ai) Both sides are printed with the new numbering, so only real wording differences show. A Change
            // that now points elsewhere or does something else says so in its first words.
            let words = diff::words(
                &text(was.block, &new_compiled, retargeted),
                &text(now.block, &new_compiled, retargeted),
            );
            changes.push(change(
                ChangeKind::Reworded,
                id,
                cite(&old_compiled, id),
                cite(&new_compiled, id),
                words,
            ));
        }
        if moved.contains(id) {
            changes.push(change(
                ChangeKind::Moved,
                id,
                cite(&old_compiled, id),
                cite(&new_compiled, id),
                Vec::new(),
            ));
        }
    }
    for section in &old_compiled.sections {
        if !new.contains_key(section.id.as_str()) {
            let words = diff::words(&text(old[section.id.as_str()].block, &old_compiled, false), "");
            changes.push(change(
                ChangeKind::Removed,
                &section.id,
                cite(&old_compiled, &section.id),
                None,
                words,
            ));
        }
    }

    changes
}

fn change(
    kind: ChangeKind,
    id: &str,
    before: Option<String>,
    after: Option<String>,
    words: Vec<WordChangeDto>,
) -> NetChangeDto {
    NetChangeDto {
        kind,
        section_id: id.to_string(),
        before,
        after,
        words,
    }
}

fn cite(compiled: &CompiledDto, id: &str) -> Option<String> {
    compiled
        .sections
        .iter()
        .find(|section| section.id == id)
        .map(|section| {
            // (ai) How a reader finds it: "Section 6.2", "Cover Page: Purpose", "Change 1 (adds to Section 6)";
            // never words cut off mid-way.
            if let Some(reference) = &section.reference {
                return reference.clone();
            }
            match (section.kind, &section.heading, &section.label, &section.amends) {
                (BlockKind::Field, Some(heading), _, _) => format!("Cover Page: {heading}"),
                (BlockKind::Change, _, Some(label), Some(amends)) => {
                    let effect = match amends.effect {
                        Effect::Replaces => "replaces",
                        Effect::AddsTo => "adds to",
                        Effect::Removes => "removes",
                    };
                    format!("{label} ({effect} {})", amends.reference)
                }
                (BlockKind::Table, ..) => "Table".to_string(),
                (_, Some(heading), _, _) => heading.clone(),
                _ => {
                    let words: Vec<&str> = section.text.split_whitespace().collect();
                    if words.len() > 8 {
                        format!("{}…", words[..8].join(" "))
                    } else {
                        words.join(" ")
                    }
                }
            }
        })
}

fn text(block: &Block, numbering: &CompiledDto, with_amends: bool) -> String {
    let mut text = block
        .heading
        .as_ref()
        .map(|heading| format!("{} ", blocks::titled(heading)))
        .unwrap_or_default();
    if with_amends && let Some(amends) = &block.amends {
        let mut effect = amends.effect.words().to_string();
        effect[..1].make_ascii_uppercase();
        let target = cite(numbering, &amends.target).unwrap_or_else(|| "a removed section".to_string());
        text.push_str(&format!("{effect} {target}: "));
    }
    for span in &block.content {
        match span {
            Span::Text { text: words } => text.push_str(words),
            Span::Ref { target } => {
                text.push_str(&cite(numbering, target).unwrap_or_else(|| "a removed section".to_string()))
            }
        }
    }
    // (ai) Word diffs drop line breaks; this mark keeps a table's rows apart (`WordDiff` starts a new line there).
    if block.kind == BlockKind::Table {
        text = text.trim().replace('\n', " \u{21b5} ");
    }
    text
}

fn placed(blocks: &[Block]) -> HashMap<&str, Placed<'_>> {
    fn walk<'a>(blocks: &'a [Block], parent: Option<&str>, into: &mut HashMap<&'a str, Placed<'a>>) {
        for block in blocks {
            into.insert(
                &block.id,
                Placed {
                    block,
                    parent: parent.map(str::to_string),
                },
            );
            walk(&block.children, Some(&block.id), into);
        }
    }
    let mut into = HashMap::new();
    walk(blocks, None, &mut into);
    into
}

/// (ai) A section moved if its parent changed, or if it is not part of the longest run of its siblings that kept
/// their order (so an insertion before it, or a neighbour moving away, does not count as moving it).
fn moved_ids(
    older: &[Block],
    newer: &[Block],
    old: &HashMap<&str, Placed>,
    new: &HashMap<&str, Placed>,
) -> HashSet<String> {
    let mut moved = HashSet::new();
    for (id, now) in new {
        if let Some(was) = old.get(id)
            && was.parent != now.parent
        {
            moved.insert(id.to_string());
        }
    }

    let mut parents: Vec<Option<String>> = vec![None];
    parents.extend(new.keys().map(|id| Some(id.to_string())));
    for parent in parents {
        let stayed = |ids: Vec<&str>| -> Vec<String> {
            ids.into_iter()
                .filter(|id| matches!((old.get(id), new.get(id)), (Some(was), Some(now)) if was.parent == now.parent))
                .map(str::to_string)
                .collect()
        };
        let before = stayed(children(older, parent.as_deref()));
        let after = stayed(children(newer, parent.as_deref()));
        // (ai) When two orders tie (e.g. neighbours swapping places), either section could be "the one that moved";
        // keep only what both tie-breaks keep, so both count as moved, while a single move stays a single move.
        let forward: HashSet<String> = longest_common(&before, &after).into_iter().collect();
        let reversed_before: Vec<String> = before.iter().rev().cloned().collect();
        let reversed_after: Vec<String> = after.iter().rev().cloned().collect();
        let backward: HashSet<String> = longest_common(&reversed_before, &reversed_after).into_iter().collect();
        moved.extend(
            after
                .into_iter()
                .filter(|id| !(forward.contains(id) && backward.contains(id))),
        );
    }

    moved
}

fn children<'a>(blocks: &'a [Block], parent: Option<&str>) -> Vec<&'a str> {
    let Some(parent) = parent else {
        return blocks.iter().map(|block| block.id.as_str()).collect();
    };
    fn find<'a>(blocks: &'a [Block], id: &str) -> Option<&'a Block> {
        blocks.iter().find_map(|block| {
            if block.id == id {
                Some(block)
            } else {
                find(&block.children, id)
            }
        })
    }
    find(blocks, parent)
        .map(|block| block.children.iter().map(|child| child.id.as_str()).collect())
        .unwrap_or_default()
}

fn longest_common(a: &[String], b: &[String]) -> Vec<String> {
    let mut table = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            table[i][j] = if a[i] == b[j] {
                table[i + 1][j + 1] + 1
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut common) = (0, 0, Vec::new());
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            common.push(a[i].clone());
            i += 1;
            j += 1;
        } else if table[i + 1][j] >= table[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    common
}

/// (ai) Keeps the numbering of published Changes: a Change in the published version that `blocks` dropped comes back
/// as a deleted Change ("Change 2. [Deleted]") in the same place, so the Changes after it keep the numbers people
/// already read, cited and maybe signed (JJ, 2026-12-12). A Change never published just goes, and the ones after it
/// renumber.
pub fn keep_published(published: &[Block], mut blocks: Vec<Block>) -> Vec<Block> {
    let mut previous: Option<&str> = None;
    for block in published {
        if block.kind == BlockKind::Change && !blocks.iter().any(|kept| kept.id == block.id) {
            let at = match previous.and_then(|id| blocks.iter().position(|kept| kept.id == id)) {
                Some(index) => index + 1,
                // (ai) First among the Changes: just before the first Change still there, or after the Cover Page.
                None => blocks
                    .iter()
                    .position(|kept| kept.kind == BlockKind::Change)
                    .or_else(|| {
                        blocks
                            .iter()
                            .rposition(|kept| matches!(kept.kind, BlockKind::Title | BlockKind::Field))
                            .map(|index| index + 1)
                    })
                    .unwrap_or(0),
            };
            blocks.insert(
                at,
                Block {
                    id: block.id.clone(),
                    kind: BlockKind::Change,
                    heading: None,
                    content: Vec::new(),
                    children: Vec::new(),
                    amends: None,
                },
            );
        }
        previous = Some(&block.id);
    }
    blocks
}
