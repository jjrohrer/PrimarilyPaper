//! (ai) A redline as a PDF, to print or send to the other side: added words underlined in green, removed words struck
//! through in red (both readable in black and white), and a line in the margin beside every section that changed.

use krilla::metadata::Metadata;

use super::{
    BODY, BOTTOM, Colour, Face, INK, LEFT, MUTED, Mark, Op, Pager, RIGHT, Role, TOP, Word, date, day, words, write,
};
use crate::domains::documents::RedlineDto;
use crate::domains::documents::blocks::BlockKind;
use crate::domains::documents::diff::{Change, WordChangeDto};
use crate::domains::documents::redline::MarkedSectionDto;

const ADDED: Colour = (21, 128, 61);
const REMOVED: Colour = (185, 28, 28);

pub fn render(redline: &RedlineDto) -> laravel::Result<Vec<u8>> {
    let mut pager = Pager::new();
    let against = format!(
        "\u{201c}{}\u{201d} version {}",
        redline.source_title, redline.source_version
    );
    let status = if redline.published { "" } else { " (draft)" };
    pager.paragraph(words("Redline", Face::Strong, INK), 14.0, LEFT, RIGHT);
    pager.y += 2.0;
    pager.paragraph(
        words(
            &format!(
                "\u{201c}{}\u{201d} version {}{status}, {}, compared with {against}.",
                redline.title,
                redline.version,
                day(redline.at)
            ),
            Face::Text,
            INK,
        ),
        9.5,
        LEFT,
        RIGHT,
    );
    let mut key = marked(words("Added text", Face::Text, INK), Change::Added);
    key.extend(words("\u{b7}", Face::Text, MUTED));
    key.extend(marked(words("Removed text", Face::Text, INK), Change::Removed));
    if !redline.sections.iter().any(MarkedSectionDto::changed) {
        key = words("The text is the same in both.", Face::Text, INK);
    }
    pager.paragraph(key, 9.5, LEFT, RIGHT);
    pager.y += 6.0;
    pager.start(Role::Decoration, "");
    pager.rule(LEFT, RIGHT - LEFT);
    pager.y += 6.0;

    for each in &redline.sections {
        let from = (pager.pages.len() - 1, pager.y);
        section(&mut pager, each);
        if each.changed() {
            margin_line(&mut pager, from);
        }
    }

    let metadata = Metadata::new()
        .title(format!("{}, compared with {against}", redline.title))
        .creator(crate::config::product_name())
        .creation_date(date(redline.at))
        .language("en".to_string());

    write(
        pager,
        &format!("{} \u{b7} version {}{status}", redline.title, redline.version),
        &format!("compared with {against}"),
        metadata,
        Vec::new(),
    )
}

fn section(pager: &mut Pager, section: &MarkedSectionDto) {
    let indent = LEFT + section.depth.saturating_sub(1) as f32 * 18.0;
    if let Some(from) = &section.moved_from {
        pager.room(BODY * 3.0);
        pager.paragraph(
            words(&format!("Moved from {from}"), Face::Text, MUTED),
            8.0,
            indent,
            RIGHT,
        );
    }
    if section.kind == BlockKind::Table {
        let rows: Vec<Vec<Vec<Word>>> = section
            .rows
            .iter()
            .enumerate()
            .map(|(at, row)| {
                let face = if at == 0 { Face::Strong } else { Face::Text };
                row.iter().map(|cell| changed_words(cell, face)).collect()
            })
            .collect();
        pager.table(&rows, indent);
        return;
    }
    let mut line = section
        .label
        .as_deref()
        .map(|label| marked(words(label, Face::Strong, INK), section.whole))
        .unwrap_or_default();
    line.extend(changed_words(&section.heading, Face::Strong));
    if section.kind == BlockKind::Title {
        line.extend(changed_words(&section.words, Face::Strong));
        let text = super::said(&line);
        pager.lead(Role::Heading(1), &text);
        pager.paragraph(line, 14.0, LEFT, RIGHT);
        pager.y += 4.0;
        return;
    }
    let headed = (!section.heading.is_empty()).then_some(((section.depth as u16 + 1).clamp(2, 6), line.len()));
    line.extend(changed_words(&section.words, Face::Text));
    pager.headed_paragraph(line, headed, BODY, indent, RIGHT);
    pager.y += 5.0;
}

fn changed_words(changes: &[WordChangeDto], face: Face) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    for change in changes {
        let mut run = marked(words(&change.text, face, INK), change.change);
        if let Some(first) = run.first_mut() {
            first.tight = !change.space_before && !out.is_empty();
        }
        out.extend(run);
    }
    out
}

fn marked(mut words: Vec<Word>, change: Change) -> Vec<Word> {
    let (mark, colour) = match change {
        Change::Same => return words,
        Change::Added => (Mark::Added, ADDED),
        Change::Removed => (Mark::Removed, REMOVED),
    };
    for word in &mut words {
        word.mark = mark;
        word.colour = colour;
    }
    words
}

/// (ai) The line beside a changed section, from where it began to here, page by page.
fn margin_line(pager: &mut Pager, (first, top): (usize, f32)) {
    pager.start(Role::Decoration, "");
    let block = pager.blocks.len() - 1;
    let last = pager.pages.len() - 1;
    let bottom = pager.y - 5.0;
    for (page, ops) in pager.pages.iter_mut().enumerate().skip(first) {
        let from = if page == first { top } else { TOP };
        let to = if page == last { bottom } else { BOTTOM };
        if to > from {
            ops.push((
                block,
                Op::Rect {
                    x: LEFT - 14.0,
                    y: from,
                    w: 1.2,
                    h: to - from,
                    colour: INK,
                },
            ));
        }
    }
}
