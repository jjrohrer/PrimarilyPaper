//! (ai) Structured edits to a block tree: reword one block, move a block with its subtree, delete a block
//! with its subtree. Edits are anchored to block ids, never to positions, so several edits proposed against
//! the same version stay meaningful as others are applied. An edit only counts if the result still compiles.

use serde::{Deserialize, Serialize};

use super::blocks::{self, Amendment, Block, BlockKind, Effect, Problems, Span};
use super::terms;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Edit {
    Reword {
        section_id: String,
        content: Vec<Span>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        heading: Option<String>,
    },
    Move {
        section_id: String,
        placement: Placement,
    },
    Delete {
        section_id: String,
    },
    /// (ai) Adds a Change (with the new block id `section_id`) that `effect`s the section `target`: how an agreement
    /// on locked standard terms says what it does differently.
    AddChange {
        section_id: String,
        target: String,
        effect: Effect,
        content: Vec<Span>,
    },
    /// (ai) Renames a defined term everywhere it is used (`terms::rename`); anchored to the section that defines it.
    RenameTerm {
        section_id: String,
        from: String,
        to: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "where", content = "section_id", rename_all = "snake_case")]
pub enum Placement {
    Before(String),
    After(String),
    Inside(String),
}

#[derive(Debug, thiserror::Error)]
pub enum EditProblem {
    #[error("There is no section `{0}`.")]
    UnknownSection(String),
    #[error("A section cannot be moved inside itself.")]
    MoveIntoItself,
    #[error("Only a numbered clause can hold sub-clauses.")]
    NotAClause,
    #[error("The result would not be a valid agreement: {0}")]
    WouldNotCompile(Problems),
    #[error(transparent)]
    Term(#[from] terms::RenameProblem),
}

impl Edit {
    pub fn section_id(&self) -> &str {
        match self {
            Edit::Reword { section_id, .. }
            | Edit::Move { section_id, .. }
            | Edit::Delete { section_id }
            | Edit::AddChange { section_id, .. }
            | Edit::RenameTerm { section_id, .. } => section_id,
        }
    }
}

/// (ai) Applies the edit to a copy of the tree and checks the result compiles.
pub fn apply(blocks: &[Block], edit: &Edit) -> Result<Vec<Block>, EditProblem> {
    let mut tree = blocks.to_vec();

    match edit {
        Edit::Reword {
            section_id,
            content,
            heading,
        } => {
            let block =
                find_mut(&mut tree, section_id).ok_or_else(|| EditProblem::UnknownSection(section_id.clone()))?;
            block.content = content.clone();
            if heading.is_some() {
                block.heading = heading.clone();
            }
        }
        Edit::Move { section_id, placement } => {
            let anchor = match placement {
                Placement::Before(anchor) | Placement::After(anchor) | Placement::Inside(anchor) => anchor,
            };
            let moving = find(&tree, section_id).ok_or_else(|| EditProblem::UnknownSection(section_id.clone()))?;
            if find(std::slice::from_ref(moving), anchor).is_some() {
                return Err(EditProblem::MoveIntoItself);
            }
            if find(&tree, anchor).is_none() {
                return Err(EditProblem::UnknownSection(anchor.clone()));
            }

            let moved = remove(&mut tree, section_id).expect("(ai) found above");
            insert(&mut tree, moved, placement)?;
        }
        Edit::Delete { section_id } => {
            remove(&mut tree, section_id).ok_or_else(|| EditProblem::UnknownSection(section_id.clone()))?;
        }
        Edit::AddChange {
            section_id,
            target,
            effect,
            content,
        } => {
            if find(&tree, target).is_none() {
                return Err(EditProblem::UnknownSection(target.clone()));
            }
            // (ai) Changes go right after the Cover Page (and any earlier Changes), before the standard terms.
            let at = tree
                .iter()
                .rposition(|block| matches!(block.kind, BlockKind::Title | BlockKind::Field | BlockKind::Change))
                .map_or(0, |last| last + 1);
            tree.insert(
                at,
                Block {
                    id: section_id.clone(),
                    kind: BlockKind::Change,
                    heading: None,
                    content: content.clone(),
                    children: Vec::new(),
                    amends: Some(Amendment {
                        target: target.clone(),
                        effect: *effect,
                    }),
                },
            );
        }
        Edit::RenameTerm { from, to, .. } => {
            let compiled = blocks::compile(&tree).map_err(EditProblem::WouldNotCompile)?;
            terms::check_rename(&compiled.sections, from, to)?;
            tree = terms::rename(&tree, from, to).0;
        }
    }

    blocks::compile(&tree).map_err(EditProblem::WouldNotCompile)?;

    Ok(tree)
}

pub fn find<'a>(blocks: &'a [Block], id: &str) -> Option<&'a Block> {
    blocks.iter().find_map(|block| {
        if block.id == id {
            Some(block)
        } else {
            find(&block.children, id)
        }
    })
}

fn find_mut<'a>(blocks: &'a mut [Block], id: &str) -> Option<&'a mut Block> {
    for block in blocks {
        if block.id == id {
            return Some(block);
        }
        if let Some(found) = find_mut(&mut block.children, id) {
            return Some(found);
        }
    }

    None
}

fn remove(blocks: &mut Vec<Block>, id: &str) -> Option<Block> {
    if let Some(index) = blocks.iter().position(|block| block.id == id) {
        return Some(blocks.remove(index));
    }

    blocks.iter_mut().find_map(|block| remove(&mut block.children, id))
}

fn insert(blocks: &mut Vec<Block>, moved: Block, placement: &Placement) -> Result<(), EditProblem> {
    if let Placement::Inside(anchor) = placement {
        let parent = find_mut(blocks, anchor).ok_or_else(|| EditProblem::UnknownSection(anchor.clone()))?;
        if parent.kind != blocks::BlockKind::Clause {
            return Err(EditProblem::NotAClause);
        }
        parent.children.push(moved);
        return Ok(());
    }

    let (Placement::Before(anchor) | Placement::After(anchor)) = placement else {
        unreachable!("(ai) Inside handled above")
    };
    let siblings = siblings_of(blocks, anchor).ok_or_else(|| EditProblem::UnknownSection(anchor.clone()))?;
    let index = siblings
        .iter()
        .position(|block| &block.id == anchor)
        .expect("(ai) anchor is among its siblings");
    let at = if matches!(placement, Placement::After(_)) {
        index + 1
    } else {
        index
    };
    siblings.insert(at, moved);

    Ok(())
}

fn siblings_of<'a>(blocks: &'a mut Vec<Block>, id: &str) -> Option<&'a mut Vec<Block>> {
    if blocks.iter().any(|block| block.id == id) {
        return Some(blocks);
    }

    blocks.iter_mut().find_map(|block| siblings_of(&mut block.children, id))
}

/// (ai) Turns text an AI or a person typed into spans: `{{2.1}}`, `{{Section 2.1}}` or `{{block-id}}` become
/// references resolved to a block id; everything else stays text. Returns the first reference it can't resolve.
pub fn spans_from_text(text: &str, resolve: impl Fn(&str) -> Option<String>) -> Result<Vec<Span>, String> {
    let mut spans = Vec::new();
    let mut rest = text;

    while let Some(start) = rest.find("{{") {
        let Some(length) = rest[start + 2..].find("}}") else {
            break;
        };
        let key = rest[start + 2..start + 2 + length].trim();
        let target = resolve(key).ok_or_else(|| key.to_string())?;

        if start > 0 {
            spans.push(Span::Text {
                text: rest[..start].to_string(),
            });
        }
        spans.push(Span::Ref { target });
        rest = &rest[start + 2 + length + 2..];
    }

    if !rest.is_empty() {
        spans.push(Span::Text { text: rest.to_string() });
    }

    Ok(spans)
}
