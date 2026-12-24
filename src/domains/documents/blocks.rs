//! (ai) The block compiler: a tree of blocks in, numbered sections, canonical legal text and its hash out.
//! Numbers are computed here and never stored, so moving a block renumbers it and every reference to it.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::domains::hashing;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    Title,
    Clause,
    Paragraph,
    /// (ai) A Cover Page value: `heading` names it ("Governing Law"), `content` is what the parties chose.
    /// Unnumbered and only at the top level; the standard terms refer to it by name.
    Field,
    /// (ai) A Change: what this agreement does differently from a section of its standard terms (`amends`).
    /// Numbered "Change 1", "Change 2"… at the top level, and wins over the Cover Page and the standard terms.
    /// One with no `amends` and no text is a published Change since deleted: it keeps its number and reads
    /// "Change 2. [Deleted]", so the Changes after it aren't renumbered (`changes::keep_published`).
    Change,
    /// (ai) A table, such as a fee schedule. Its text is one line per row, the header row first, with cells separated
    /// by "|" (`table_rows`); that is also how it reads in the hashed text. Unnumbered, like a paragraph.
    Table,
}

/// (ai) How a Change affects its section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Replaces,
    AddsTo,
    Removes,
}

impl Effect {
    pub fn words(self) -> &'static str {
        match self {
            Effect::Replaces => "replaces",
            Effect::AddsTo => "adds to",
            Effect::Removes => "removes",
        }
    }
}

/// (ai) Which section a Change changes (a block id, so it survives renumbering) and how.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Amendment {
    pub target: String,
    pub effect: Effect,
}

/// (ai) A Change as read: its effect and the section it points at, by id and by today's number.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AmendmentDto {
    pub target: String,
    pub effect: Effect,
    pub reference: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Block {
    pub id: String,
    pub kind: BlockKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    #[serde(default)]
    pub content: Vec<Span>,
    #[serde(default)]
    pub children: Vec<Block>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amends: Option<Amendment>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Span {
    Text { text: String },
    Ref { target: String },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ResolvedSpan {
    Text { text: String },
    Ref { target: String, label: String },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SectionDto {
    pub id: String,
    pub kind: BlockKind,
    pub depth: usize,
    pub parent_id: Option<String>,
    pub label: Option<String>,
    pub reference: Option<String>,
    pub heading: Option<String>,
    pub text: String,
    pub spans: Vec<ResolvedSpan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amends: Option<AmendmentDto>,
    /// (ai) On a section of the standard terms: the Changes that amend it ("Removed by Change 3"), shown beside it
    /// so the body never reads as if it still applies unchanged (lawyer round 4, item 6). Not part of the text.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub amended_by: Vec<AmendedByDto>,
}

/// (ai) One Change that amends a section, as the section shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AmendedByDto {
    pub change_id: String,
    pub label: String,
    pub effect: Effect,
}

#[derive(Clone, Debug)]
pub struct CompiledDto {
    pub sections: Vec<SectionDto>,
    pub canonical_text: String,
    pub content_hash: String,
}

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum Problem {
    #[error("Block id `{0}` is used more than once.")]
    DuplicateId(String),
    #[error("Block `{from}` refers to `{target}`, which does not exist.")]
    MissingTarget { from: String, target: String },
    #[error("Block `{from}` refers to `{target}`, which is not a numbered clause.")]
    UnnumberedTarget { from: String, target: String },
    #[error("Block `{0}` is not a clause, so it cannot have sub-clauses.")]
    ChildrenOutsideClause(String),
    #[error("Block `{0}` has a heading that is blank or ends in a full stop (the full stop is added when printed).")]
    BadHeading(String),
    #[error("Cover Page field `{0}` needs a name and must sit at the top level, not inside a clause.")]
    BadField(String),
    #[error(
        "Change `{0}` must sit at the top level, name a numbered section of the terms, and have text unless it removes that section."
    )]
    BadChange(String),
    #[error("Table `{0}` needs at least one filled cell and has no heading of its own.")]
    BadTable(String),
}

#[derive(Debug, thiserror::Error)]
#[error("{}", .0.iter().map(ToString::to_string).collect::<Vec<_>>().join(" "))]
pub struct Problems(pub Vec<Problem>);

impl CompiledDto {
    /// (ai) Finds a section by block id, number ("2.1", "2.1(a)") or reference ("Section 2.1").
    pub fn find(&self, key: &str) -> Option<&SectionDto> {
        let key = key.trim();
        let number = key.strip_prefix("Section ").unwrap_or(key).trim_end_matches('.');

        self.sections.iter().find(|section| {
            section.id == key
                || section
                    .reference
                    .as_deref()
                    .and_then(|reference| reference.strip_prefix("Section "))
                    .is_some_and(|reference| reference == number)
        })
    }

    /// (ai) The section and everything nested under it, in document order.
    pub fn subtree(&self, id: &str) -> Vec<&SectionDto> {
        let mut inside = HashSet::from([id.to_string()]);

        self.sections
            .iter()
            .filter(|section| {
                let belongs =
                    section.id == id || section.parent_id.as_ref().is_some_and(|parent| inside.contains(parent));
                if belongs {
                    inside.insert(section.id.clone());
                }
                belongs
            })
            .collect()
    }
}

pub fn compile(blocks: &[Block]) -> Result<CompiledDto, Problems> {
    let mut problems = Vec::new();
    let mut outline = Vec::new();
    walk(blocks, &[], None, 1, &mut outline, &mut HashSet::new(), &mut problems);

    let references: HashMap<&str, Option<String>> = outline
        .iter()
        .map(|entry| (entry.block.id.as_str(), entry.path.as_deref().map(reference)))
        .collect();

    let mut sections: Vec<SectionDto> = outline
        .iter()
        .map(|entry| resolve(entry, &references, &mut problems))
        .collect();
    let amending: Vec<(String, AmendedByDto)> = sections
        .iter()
        .filter_map(|section| {
            let amends = section.amends.as_ref()?;
            Some((
                amends.target.clone(),
                AmendedByDto {
                    change_id: section.id.clone(),
                    label: section.label.clone()?,
                    effect: amends.effect,
                },
            ))
        })
        .collect();
    for (target, by) in amending {
        if let Some(section) = sections.iter_mut().find(|section| section.id == target) {
            section.amended_by.push(by);
        }
    }

    if !problems.is_empty() {
        return Err(Problems(problems));
    }

    let canonical_text = hashing::canonical(&legal_text(&sections));
    let content_hash = hashing::sha256(&canonical_text);

    Ok(CompiledDto {
        sections,
        canonical_text,
        content_hash,
    })
}

struct Entry<'a> {
    block: &'a Block,
    depth: usize,
    parent_id: Option<String>,
    path: Option<Vec<usize>>,
    change: Option<usize>,
}

fn walk<'a>(
    blocks: &'a [Block],
    parent_path: &[usize],
    parent_id: Option<&str>,
    depth: usize,
    outline: &mut Vec<Entry<'a>>,
    seen: &mut HashSet<String>,
    problems: &mut Vec<Problem>,
) {
    let mut ordinal = 0;
    let mut changes = 0;

    for block in blocks {
        if !seen.insert(block.id.clone()) {
            problems.push(Problem::DuplicateId(block.id.clone()));
        }

        let path = (block.kind == BlockKind::Clause).then(|| {
            ordinal += 1;
            [parent_path, &[ordinal]].concat()
        });

        if let Some(heading) = &block.heading
            && (heading.trim().is_empty() || heading.trim_end().ends_with('.'))
        {
            problems.push(Problem::BadHeading(block.id.clone()));
        }

        if block.kind == BlockKind::Field && (block.heading.is_none() || depth > 1) {
            problems.push(Problem::BadField(block.id.clone()));
        }

        if block.kind == BlockKind::Table && (block.heading.is_some() || blank_table(&block.content)) {
            problems.push(Problem::BadTable(block.id.clone()));
        }

        let change = (block.kind == BlockKind::Change).then(|| {
            changes += 1;
            changes
        });
        let text_needed = block
            .amends
            .as_ref()
            .is_some_and(|amends| amends.effect != Effect::Removes);
        let deleted = block.amends.is_none() && blank(&block.content);
        if block.kind == BlockKind::Change
            && (depth > 1 || (block.amends.is_none() && !deleted) || (text_needed && blank(&block.content)))
        {
            problems.push(Problem::BadChange(block.id.clone()));
        }

        if path.is_none() && !block.children.is_empty() {
            problems.push(Problem::ChildrenOutsideClause(block.id.clone()));
        }

        outline.push(Entry {
            block,
            depth,
            parent_id: parent_id.map(str::to_string),
            path: path.clone(),
            change,
        });

        if let Some(path) = &path {
            walk(
                &block.children,
                path,
                Some(&block.id),
                depth + 1,
                outline,
                seen,
                problems,
            );
        }
    }
}

fn resolve(entry: &Entry, references: &HashMap<&str, Option<String>>, problems: &mut Vec<Problem>) -> SectionDto {
    let spans: Vec<ResolvedSpan> = entry
        .block
        .content
        .iter()
        .map(|span| match span {
            Span::Text { text } => ResolvedSpan::Text { text: text.clone() },
            Span::Ref { target } => {
                let from = entry.block.id.clone();
                let label = match references.get(target.as_str()) {
                    Some(Some(reference)) => reference.clone(),
                    Some(None) => {
                        problems.push(Problem::UnnumberedTarget {
                            from,
                            target: target.clone(),
                        });
                        String::new()
                    }
                    None => {
                        problems.push(Problem::MissingTarget {
                            from,
                            target: target.clone(),
                        });
                        String::new()
                    }
                };
                ResolvedSpan::Ref {
                    target: target.clone(),
                    label,
                }
            }
        })
        .collect();

    let mut text: String = spans
        .iter()
        .map(|span| match span {
            ResolvedSpan::Text { text } => text.as_str(),
            ResolvedSpan::Ref { label, .. } => label.as_str(),
        })
        .collect();
    let mut spans = spans;
    if is_deleted_change(entry.block) {
        text = DELETED.to_string();
        spans = vec![ResolvedSpan::Text { text: text.clone() }];
    }

    let amends = entry.block.amends.as_ref().map(|amends| {
        let reference = match references.get(amends.target.as_str()) {
            Some(Some(reference)) => reference.clone(),
            _ => {
                problems.push(Problem::BadChange(entry.block.id.clone()));
                String::new()
            }
        };
        AmendmentDto {
            target: amends.target.clone(),
            effect: amends.effect,
            reference,
        }
    });

    SectionDto {
        id: entry.block.id.clone(),
        kind: entry.block.kind,
        depth: entry.depth,
        parent_id: entry.parent_id.clone(),
        label: entry
            .change
            .map(|number| format!("Change {number}"))
            .or_else(|| entry.path.as_deref().map(label)),
        reference: entry.path.as_deref().map(reference),
        heading: entry.block.heading.clone(),
        text,
        spans,
        amends,
        amended_by: Vec::new(),
    }
}

/// (ai) A table's rows and cells from its text. Every row has as many cells as the longest one. A "|" that belongs to a
/// cell is written "\|".
pub fn table_rows(text: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut cells = vec![String::new()];
            let mut characters = line.chars().peekable();
            while let Some(character) = characters.next() {
                let cell = cells.last_mut().expect("(ai) never empty");
                match character {
                    '\\' if characters.peek() == Some(&'|') => cell.extend(characters.next()),
                    '|' => cells.push(String::new()),
                    other => cell.push(other),
                }
            }
            cells.iter().map(|cell| cell.trim().to_string()).collect()
        })
        .collect();
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    for row in &mut rows {
        row.resize(columns, String::new());
    }

    rows
}

/// (ai) Rows of cells as a table's text (the reverse of `table_rows`).
pub fn table_text(rows: &[Vec<String>]) -> String {
    rows.iter()
        .map(|row| {
            row.iter()
                .map(|cell| {
                    cell.split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .replace('|', "\\|")
                })
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn blank_table(content: &[Span]) -> bool {
    content.iter().all(
        |span| matches!(span, Span::Text { text } if text.chars().all(|c| c.is_whitespace() || c == '|' || c == '\\')),
    )
}

fn blank(content: &[Span]) -> bool {
    content
        .iter()
        .all(|span| matches!(span, Span::Text { text } if text.trim().is_empty()))
}

/// (ai) Standard legal numbering: 1. / 1.1 / (a) / (i) / (A).
fn label(path: &[usize]) -> String {
    let last = path[path.len() - 1];

    match path.len() {
        1 => format!("{last}."),
        2 => format!("{}.{last}", path[0]),
        _ => format!("({})", marker(path.len(), last)),
    }
}

/// (ai) How another clause cites this one: "Section 1", "Section 1.2", "Section 1.2(a)(i)".
fn reference(path: &[usize]) -> String {
    let mut reference = format!("Section {}", path[0]);

    if let Some(second) = path.get(1) {
        reference.push_str(&format!(".{second}"));
    }

    for (index, ordinal) in path.iter().enumerate().skip(2) {
        reference.push_str(&format!("({})", marker(index + 1, *ordinal)));
    }

    reference
}

fn marker(depth: usize, ordinal: usize) -> String {
    match depth {
        3 => letters(ordinal),
        4 => roman(ordinal),
        _ => letters(ordinal).to_uppercase(),
    }
}

/// (ai) a … z, then aa, bb, … as legal drafting does.
fn letters(ordinal: usize) -> String {
    let letter = (b'a' + ((ordinal - 1) % 26) as u8) as char;

    letter.to_string().repeat((ordinal - 1) / 26 + 1)
}

fn roman(mut ordinal: usize) -> String {
    const NUMERALS: [(usize, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut roman = String::new();

    for (value, numeral) in NUMERALS {
        while ordinal >= value {
            roman.push_str(numeral);
            ordinal -= value;
        }
    }

    roman
}

/// (ai) The sentence the hashed text puts before the first Change. Every view of the text shows it too (`ClauseText`,
/// the PDF), so nothing that was signed is left unseen.
pub const CHANGES_INTRO: &str =
    "Changes. Where they conflict, these Changes control over the Cover Page and the Standard Terms.";
/// (ai) What a deleted Change reads, after its number.
pub const DELETED: &str = "[Deleted]";

/// (ai) A published Change since deleted: kept, with no section and no text, only to hold its number.
pub fn is_deleted_change(block: &Block) -> bool {
    block.kind == BlockKind::Change && block.amends.is_none() && blank(&block.content)
}

const CHANGES_LEAD: &str =
    "Changes. Where they conflict, these Changes control over the Cover Page and the Standard Terms.\n\n";

/// (ai) One block per paragraph, a blank line between blocks, four spaces of indent per nesting level.
/// (ai) A section's heading as printed: a full stop follows it, unless it ends in its own punctuation ("Fees:").
pub fn titled(heading: &str) -> String {
    if heading.ends_with([':', '?', '!']) {
        heading.to_string()
    } else {
        format!("{heading}.")
    }
}

fn legal_text(sections: &[SectionDto]) -> String {
    let first_change = sections.iter().position(|section| section.kind == BlockKind::Change);

    sections
        .iter()
        .enumerate()
        .map(|(index, section)| {
            let lead = if Some(index) == first_change { CHANGES_LEAD } else { "" };
            let indent = "    ".repeat(section.depth - 1);
            let text = section.text.split_whitespace().collect::<Vec<_>>().join(" ");
            let line = match (section.kind, &section.label, &section.heading) {
                (BlockKind::Title, _, _) => format!("# {text}"),
                // (ai) A line per row, indented alike, so rows stay rows in the text that is hashed.
                (BlockKind::Table, _, _) => section
                    .text
                    .lines()
                    .map(|row| row.split_whitespace().collect::<Vec<_>>().join(" "))
                    .filter(|row| !row.is_empty())
                    .collect::<Vec<_>>()
                    .join(&format!("\n{indent}")),
                (BlockKind::Field, _, Some(name)) => format!("{name}: {text}").trim_end().to_string(),
                (BlockKind::Change, Some(label), _) => match &section.amends {
                    Some(amends) => format!("{label} ({} {}). {text}", amends.effect.words(), amends.reference)
                        .trim_end()
                        .to_string(),
                    None => format!("{label}. {text}"),
                },
                (_, Some(label), Some(heading)) if text.is_empty() => format!("{label} {}", titled(heading)),
                (_, Some(label), Some(heading)) => format!("{label} {} {text}", titled(heading)),
                (_, Some(label), None) => format!("{label} {text}"),
                (_, None, _) => text,
            };
            format!("{lead}{indent}{line}")
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// (ai) A fingerprint of an agreement's standard terms: its clauses and paragraphs (with everything nested in them),
/// leaving out the title, the Cover Page and the Changes. An agreement on standard terms keeps this unchanged.
/// (ai) The Standard Terms block of a signed text, cut by a fixed rule anyone can repeat: from the first top-level
/// clause line ("1. …") up to, not including, the publisher's credit line ("Based on the …"), with exactly one
/// newline at the end. Cover Page lines read "Heading: value" and Changes "Change N …", so neither is mistaken for
/// clause 1. None for an agreement with no numbered terms or no credit (written from scratch).
pub fn standard_terms(canonical_text: &str) -> Option<String> {
    let lines: Vec<&str> = canonical_text.lines().collect();
    let start = lines.iter().position(|line| line.starts_with("1. "))?;
    let end = start
        + lines[start..]
            .iter()
            .position(|line| line.starts_with("Based on the "))?;
    let block = lines[start..end].join("\n");
    Some(format!("{}\n", block.trim_end()))
}

/// (ai) A signed text cut into the parts a reader thinks in, by fixed rules anyone can repeat (the same as
/// `standard_terms`): the title line ("# …"), the Cover Page (everything after the title up to the Changes or the
/// first clause), the Changes (from "Changes. Where they conflict" up to the first clause), the Standard Terms ("1. "
/// up to "Based on the …") and the credit. Each part keeps its lines exactly; empty when the text has no such part.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextParts {
    pub title: String,
    pub cover: String,
    pub changes: String,
    pub terms: String,
    pub credit: String,
}

impl TextParts {
    /// (ai) SHA-256 of one part, its trailing blank lines trimmed and one newline added; "" for an empty part.
    pub fn hash(part: &str) -> String {
        let trimmed = part.trim_end();
        if trimmed.is_empty() {
            String::new()
        } else {
            hashing::sha256(&format!("{trimmed}\n"))
        }
    }
}

pub fn parts(canonical_text: &str) -> TextParts {
    let lines: Vec<&str> = canonical_text.lines().collect();
    let body_start = usize::from(lines.first().is_some_and(|line| line.starts_with("# ")));
    let title = if body_start == 1 {
        lines[0][2..].to_string()
    } else {
        String::new()
    };
    let terms_start = lines.iter().position(|line| line.starts_with("1. "));
    let credit_start = terms_start.and_then(|start| {
        lines[start..]
            .iter()
            .position(|line| line.starts_with("Based on the "))
            .map(|at| start + at)
    });
    let changes_start = lines[body_start..terms_start.unwrap_or(lines.len())]
        .iter()
        .position(|line| line.starts_with("Changes. Where they conflict"))
        .map(|at| at + body_start);
    let join = |from: usize, to: usize| lines[from.min(to)..to].join("\n").trim().to_string();
    let cover_end = changes_start.or(terms_start).unwrap_or(lines.len());
    TextParts {
        title,
        cover: join(body_start, cover_end),
        changes: changes_start
            .map(|start| join(start, terms_start.unwrap_or(lines.len())))
            .unwrap_or_default(),
        terms: match (terms_start, credit_start) {
            (Some(start), Some(end)) => join(start, end),
            (Some(start), None) => join(start, lines.len()),
            _ => String::new(),
        },
        credit: credit_start.map(|start| join(start, lines.len())).unwrap_or_default(),
    }
}

/// (ai) SHA-256 of the Standard Terms block (`standard_terms`): the same for every agreement on the same, unchanged
/// standard, whatever its Cover Page and Changes say.
pub fn standard_terms_fingerprint(canonical_text: &str) -> Option<String> {
    standard_terms(canonical_text).map(|text| hashing::sha256(&text))
}

pub fn standard_fingerprint(blocks: &[Block]) -> String {
    let standard: Vec<&Block> = blocks
        .iter()
        .filter(|block| matches!(block.kind, BlockKind::Clause | BlockKind::Paragraph | BlockKind::Table))
        .collect();

    hashing::sha256(&serde_json::to_string(&standard).unwrap_or_default())
}

/// (ai) "Section 4", "clause 2.1(a)", "Sections 3": a section number written as words.
pub static TYPED_REFERENCE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?i)\b(?:sections?|clauses?)\s+(\d+(?:\.\d+)*(?:\([a-z0-9]{1,4}\))*)")
        .expect("(ai) valid pattern")
});

/// (ai) On standard terms the sections never move, so a "Section 5" typed into a Cover Page field or a Change always
/// means the standard's Section 5: it's shown and followed as a reference (ED-19, JJ). The text, and so every
/// fingerprint, is unchanged; only how the page draws those words. Numbers the standard doesn't have stay words.
pub fn recognise_typed_references(sections: &mut [SectionDto]) {
    let by_reference: HashMap<String, String> = sections
        .iter()
        .filter(|section| matches!(section.kind, BlockKind::Clause | BlockKind::Paragraph))
        .filter_map(|section| Some((section.reference.clone()?.to_lowercase(), section.id.clone())))
        .collect();
    for section in sections
        .iter_mut()
        .filter(|section| matches!(section.kind, BlockKind::Field | BlockKind::Change))
    {
        let mut spans = Vec::with_capacity(section.spans.len());
        for span in std::mem::take(&mut section.spans) {
            let ResolvedSpan::Text { text } = span else {
                spans.push(span);
                continue;
            };
            let mut rest = 0;
            for found in TYPED_REFERENCE.captures_iter(&text) {
                let whole = found.get(0).expect("(ai) a match has a whole");
                let Some(target) = by_reference.get(&format!("section {}", found[1].to_lowercase())) else {
                    continue;
                };
                if whole.start() > rest {
                    spans.push(ResolvedSpan::Text {
                        text: text[rest..whole.start()].to_string(),
                    });
                }
                spans.push(ResolvedSpan::Ref {
                    target: target.clone(),
                    label: whole.as_str().to_string(),
                });
                rest = whole.end();
            }
            if rest < text.len() {
                spans.push(ResolvedSpan::Text {
                    text: text[rest..].to_string(),
                });
            }
        }
        section.spans = spans;
    }
}
