//! (ai) Combines two people's edits to one agreement (or one person's in two tabs) when they touched different
//! sections. Works on block ids, so a section edited here and moved there keeps both. Anything the two sides decided
//! differently (the same section's words, one deleting what the other edited) is not combined: a contract's wording is
//! never chosen by the app.

use std::collections::{HashMap, HashSet};

use super::blocks::{self, Block};

/// (ai) `mine` and `theirs`, each edited from `base`, as one tree. None when they conflict, or when the two together
/// would not be a valid agreement (one deleted a section the other now refers to).
pub fn merge(base: &[Block], mine: &[Block], theirs: &[Block]) -> Option<Vec<Block>> {
    if mine == base || mine == theirs {
        return Some(theirs.to_vec());
    }
    if theirs == base {
        return Some(mine.to_vec());
    }
    let (base, mine, theirs) = (Tree::of(base), Tree::of(mine), Tree::of(theirs));
    let mut kept: HashMap<&str, Block> = HashMap::new();

    for id in mine.nodes.keys().chain(theirs.nodes.keys()) {
        if kept.contains_key(id) {
            continue;
        }
        match (base.nodes.get(id), mine.nodes.get(id), theirs.nodes.get(id)) {
            (Some(was), Some(ours), Some(other)) => {
                kept.insert(id, pick(&was.own, &ours.own, &other.own)?.clone());
            }
            // (ai) Deleted on one side: fine unless the other side changed or moved it...
            (Some(was), Some(left), None) | (Some(was), None, Some(left)) if was != left => return None,
            (Some(_), ..) => {}
            (None, Some(ours), Some(other)) if ours != other => return None,
            (None, Some(added), _) | (None, None, Some(added)) => {
                kept.insert(id, added.own.clone());
            }
            (None, None, None) => {}
        }
    }

    let mut order: HashMap<Option<&str>, Vec<&str>> = HashMap::new();
    for parent in std::iter::once(None).chain(kept.keys().map(|id| Some(*id))) {
        let list = arrange(base.under(parent), mine.under(parent), theirs.under(parent))?;
        order.insert(parent, list.into_iter().filter(|id| kept.contains_key(id)).collect());
    }

    let mut placed = HashSet::new();
    let merged = build(None, &order, &kept, &mut placed)?;
    // (ai) Each kept section must land exactly once: both sides moving one, or one side adding under what the other
    // deleted, shows up here...
    (placed.len() == kept.len() && blocks::compile(&merged).is_ok()).then_some(merged)
}

#[derive(PartialEq)]
struct Node<'a> {
    parent: Option<&'a str>,
    own: Block,
}

#[derive(Default)]
struct Tree<'a> {
    nodes: HashMap<&'a str, Node<'a>>,
    children: HashMap<Option<&'a str>, Vec<&'a str>>,
}

impl<'a> Tree<'a> {
    fn of(blocks: &'a [Block]) -> Self {
        let mut tree = Self::default();
        tree.read(blocks, None);
        tree
    }

    fn read(&mut self, blocks: &'a [Block], parent: Option<&'a str>) {
        for block in blocks {
            let own = Block {
                id: block.id.clone(),
                kind: block.kind,
                heading: block.heading.clone(),
                content: block.content.clone(),
                children: Vec::new(),
                amends: block.amends.clone(),
            };
            self.nodes.insert(&block.id, Node { parent, own });
            self.children.entry(parent).or_default().push(&block.id);
            self.read(&block.children, Some(&block.id));
        }
    }

    fn under(&self, parent: Option<&'a str>) -> &[&'a str] {
        self.children.get(&parent).map_or(&[], Vec::as_slice)
    }
}

/// (ai) The side that changed, or None when both did, differently.
fn pick<'a, T: PartialEq + ?Sized>(base: &T, mine: &'a T, theirs: &'a T) -> Option<&'a T> {
    if mine == base || mine == theirs {
        Some(theirs)
    } else if theirs == base {
        Some(mine)
    } else {
        None
    }
}

/// (ai) One level's sections in order. When both sides changed the level, additions and removals combine; two
/// different reorderings don't.
fn arrange<'a>(base: &[&'a str], mine: &[&'a str], theirs: &[&'a str]) -> Option<Vec<&'a str>> {
    if let Some(list) = pick(base, mine, theirs) {
        return Some(list.to_vec());
    }
    let shared = |list: &[&'a str]| -> Vec<&'a str> {
        list.iter()
            .filter(|id| base.contains(id) && mine.contains(id) && theirs.contains(id))
            .copied()
            .collect()
    };
    if shared(mine) != shared(base) || shared(theirs) != shared(base) {
        return None;
    }

    let mut list: Vec<&str> = theirs
        .iter()
        .filter(|id| mine.contains(id) || !base.contains(id))
        .copied()
        .collect();
    for (index, id) in mine.iter().enumerate() {
        if base.contains(id) || list.contains(id) {
            continue;
        }
        let at = mine[..index]
            .iter()
            .rev()
            .find_map(|earlier| list.iter().position(|each| each == earlier))
            .map_or(0, |position| position + 1);
        list.insert(at, id);
    }

    Some(list)
}

fn build<'a>(
    parent: Option<&'a str>,
    order: &HashMap<Option<&'a str>, Vec<&'a str>>,
    kept: &HashMap<&'a str, Block>,
    placed: &mut HashSet<&'a str>,
) -> Option<Vec<Block>> {
    let mut list = Vec::new();
    for &id in order.get(&parent).into_iter().flatten() {
        if !placed.insert(id) {
            return None;
        }
        let mut block = kept.get(id)?.clone();
        block.children = build(Some(id), order, kept, placed)?;
        list.push(block);
    }

    Some(list)
}
