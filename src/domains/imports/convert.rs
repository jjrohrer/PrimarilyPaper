//! (ai) Turns an old contract (a Word file or a PDF with real text) into blocks: a title, numbered clauses nested by
//! their numbering or heading level, and plain paragraphs. The original's own numbers are dropped, because the app
//! numbers clauses itself; the person checks the result against the original before relying on it.

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::sync::LazyLock;

use quick_xml::events::Event;
use regex::Regex;

use crate::domains::documents::blocks::{self, Block, BlockKind, Span};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Word,
    Pdf,
}

impl Format {
    pub fn content_type(self) -> &'static str {
        match self {
            Format::Word => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Format::Pdf => "application/pdf",
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Format::Word => "Word file",
            Format::Pdf => "PDF",
        }
    }
}

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum ConvertError {
    #[error("This isn't a Word file (.docx) or a PDF.")]
    Unrecognised,
    #[error("This file couldn't be read. It may be damaged or password-protected.")]
    Unreadable,
    #[error("No text was found in this file. A scanned PDF needs text recognition (OCR) before it can be imported.")]
    NoText,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Converted {
    pub format: Format,
    /// (ai) The contract's own title line, when the file has one.
    pub title: Option<String>,
    pub blocks: Vec<Block>,
}

/// (ai) The file's format from its first bytes, never from the name the browser sent.
pub fn format_of(bytes: &[u8]) -> Option<Format> {
    if bytes.starts_with(b"%PDF") {
        Some(Format::Pdf)
    } else if bytes.starts_with(b"PK\x03\x04") {
        Some(Format::Word)
    } else {
        None
    }
}

pub fn convert(bytes: &[u8]) -> Result<Converted, ConvertError> {
    let format = format_of(bytes).ok_or(ConvertError::Unrecognised)?;
    let paragraphs = match format {
        Format::Word => word_paragraphs(bytes)?,
        Format::Pdf => pdf_paragraphs(bytes)?,
    };
    if paragraphs.iter().all(|each| each.text.trim().is_empty()) {
        return Err(ConvertError::NoText);
    }
    let (title, blocks) = structure(paragraphs);

    Ok(Converted { format, title, blocks })
}

/// (ai) One paragraph as the file has it, with what the file says about its role.
#[derive(Clone, Debug, Default, PartialEq)]
struct Paragraph {
    text: String,
    /// (ai) A heading style's level (Heading 1 → 1).
    heading: Option<usize>,
    /// (ai) Word's own list numbering level (0 for the top level).
    list: Option<usize>,
    /// (ai) Styled as the document's title.
    title: bool,
}

fn word_paragraphs(bytes: &[u8]) -> Result<Vec<Paragraph>, ConvertError> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| ConvertError::Unreadable)?;
    let document = read_entry(&mut archive, "word/document.xml").ok_or(ConvertError::Unrecognised)?;
    let styles = read_entry(&mut archive, "word/styles.xml")
        .map(|xml| style_names(&xml))
        .unwrap_or_default();

    let mut reader = quick_xml::Reader::from_str(&document);
    let mut paragraphs = Vec::new();
    let mut current: Option<Paragraph> = None;
    let mut in_text = false;
    let mut in_num = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(tag)) | Ok(Event::Empty(tag)) => {
                let name = tag.name();
                match name.as_ref() {
                    "w:p" => current = Some(Paragraph::default()),
                    "w:t" => in_text = true,
                    "w:tab" | "w:br" => {
                        if let Some(paragraph) = current.as_mut() {
                            paragraph.text.push(' ');
                        }
                    }
                    "w:numPr" => in_num = true,
                    "w:ilvl" if in_num => {
                        if let (Some(paragraph), Some(level)) = (current.as_mut(), attribute(&tag, "w:val")) {
                            paragraph.list = level.parse().ok();
                        }
                    }
                    "w:numId" if in_num => {
                        // (ai) A numbering id of 0 means "no numbering here" in Word.
                        if let Some(paragraph) = current.as_mut() {
                            match attribute(&tag, "w:val").as_deref() {
                                Some("0") => paragraph.list = None,
                                _ => paragraph.list = paragraph.list.or(Some(0)),
                            }
                        }
                    }
                    "w:pStyle" => {
                        if let (Some(paragraph), Some(id)) = (current.as_mut(), attribute(&tag, "w:val")) {
                            let name = styles.get(&id).cloned().unwrap_or(id);
                            apply_style(paragraph, &name);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(text)) if in_text => {
                if let Some(paragraph) = current.as_mut() {
                    paragraph.text.push_str(&text.into_inner());
                }
            }
            Ok(Event::GeneralRef(reference)) if in_text => {
                if let Some(paragraph) = current.as_mut() {
                    let name = reference.into_inner().to_string();
                    let character = match name.as_str() {
                        "amp" => Some('&'),
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "quot" => Some('"'),
                        "apos" => Some('\''),
                        numeric => numeric
                            .strip_prefix("#x")
                            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                            .or_else(|| numeric.strip_prefix('#').and_then(|dec| dec.parse().ok()))
                            .and_then(char::from_u32),
                    };
                    paragraph.text.extend(character);
                }
            }
            Ok(Event::End(tag)) => match tag.name().as_ref() {
                "w:t" => in_text = false,
                "w:numPr" => in_num = false,
                "w:p" => {
                    if let Some(mut paragraph) = current.take() {
                        paragraph.text = squeeze(&paragraph.text);
                        if !paragraph.text.is_empty() {
                            paragraphs.push(paragraph);
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => return Err(ConvertError::Unreadable),
            _ => {}
        }
    }

    Ok(paragraphs)
}

fn read_entry(archive: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Option<String> {
    let mut entry = archive.by_name(name).ok()?;
    let mut xml = String::new();
    entry.read_to_string(&mut xml).ok()?;
    Some(xml)
}

/// (ai) Style ids to their names ("Heading1" → "heading 1"); a translated Word stores the id in another language.
fn style_names(xml: &str) -> HashMap<String, String> {
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut names = HashMap::new();
    let mut id: Option<String> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag)) | Ok(Event::Empty(tag)) => match tag.name().as_ref() {
                "w:style" => id = attribute(&tag, "w:styleId"),
                "w:name" => {
                    if let (Some(id), Some(name)) = (id.clone(), attribute(&tag, "w:val")) {
                        names.insert(id, name);
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    names
}

fn attribute(tag: &quick_xml::events::BytesStart, key: &str) -> Option<String> {
    tag.attributes()
        .flatten()
        .find(|each| each.key.as_ref() == key)
        .and_then(|each| {
            each.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .ok()
                .map(|value| value.to_string())
        })
}

fn apply_style(paragraph: &mut Paragraph, name: &str) {
    static HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^heading\s*(\d)$").unwrap());
    let name = name.trim();
    if name.eq_ignore_ascii_case("title") {
        paragraph.title = true;
    } else if let Some(level) = HEADING.captures(name) {
        paragraph.heading = level[1].parse().ok();
    }
}

fn pdf_paragraphs(bytes: &[u8]) -> Result<Vec<Paragraph>, ConvertError> {
    let text = pdf_extract::extract_text_from_mem(bytes).map_err(|_| ConvertError::Unreadable)?;
    Ok(paragraphs_from_lines(&text))
}

/// (ai) A PDF has lines, not paragraphs: a blank line ends one, and so does a line that starts a numbered item.
/// Page numbers are dropped, and a word broken across lines ("con-" / "tract") is joined again.
fn paragraphs_from_lines(text: &str) -> Vec<Paragraph> {
    static PAGE_NUMBER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^(page\s+)?-?\s*\d+\s*-?(\s+of\s+\d+)?$").unwrap());

    let mut paragraphs: Vec<Paragraph> = Vec::new();
    let mut open = String::new();
    let close = |open: &mut String, paragraphs: &mut Vec<Paragraph>| {
        let text = squeeze(open);
        if !text.is_empty() {
            paragraphs.push(Paragraph {
                text,
                ..Paragraph::default()
            });
        }
        open.clear();
    };

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            close(&mut open, &mut paragraphs);
            continue;
        }
        if PAGE_NUMBER.is_match(line) {
            continue;
        }
        let numbered = numbering(line);
        if numbered.is_some() {
            close(&mut open, &mut paragraphs);
        }
        if open.ends_with('-') && line.starts_with(|c: char| c.is_lowercase()) {
            open.pop();
        } else if !open.is_empty() {
            open.push(' ');
        }
        open.push_str(line);
        // (ai) "2. Fees" alone on its line is a heading; the text under it is its own paragraph.
        if let Some(Numbering::Decimal { rest, .. }) = numbered
            && rest.split_whitespace().count() <= 8
            && !rest.ends_with(['.', ';', ','])
        {
            close(&mut open, &mut paragraphs);
        }
    }
    close(&mut open, &mut paragraphs);

    paragraphs
}

/// (ai) The PDF path after its text is read out: lines in, a title and blocks out. Public for tests.
pub fn from_lines(text: &str) -> (Option<String>, Vec<Block>) {
    structure(paragraphs_from_lines(text))
}

/// (ai) A paragraph's own numbering: how deep it sits, and the text after the number.
#[derive(Debug, PartialEq)]
enum Numbering<'a> {
    /// (ai) "3.", "3.2", "Section 3.2": depth is the number of parts.
    Decimal { depth: usize, rest: &'a str },
    /// (ai) "(a)" or "a.": one below the last decimal clause.
    Letter { rest: &'a str },
    /// (ai) "(i)", "(iv)": one below a lettered item.
    Roman { rest: &'a str },
}

fn numbering(text: &str) -> Option<Numbering<'_>> {
    static DECIMAL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?i:(?:section|article|clause)\s+)?(\d{1,3}(?:\.\d{1,3})*)(?:\.|\))?\s+(\S.*)$").unwrap()
    });
    static ROMAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\(([ivxl]{1,5})\)\s+(\S.*)$").unwrap());
    static LETTER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:\(([a-z]{1,2})\)|([a-z])[.)])\s+(\S.*)$").unwrap());

    if let Some(found) = DECIMAL.captures(text) {
        let number = found.get(1).unwrap().as_str();
        // (ai) "2026 Services Agreement" or "30 days" is a sentence, not a clause number.
        if !number.contains('.') && text[..found.get(1).unwrap().end()].len() == number.len() {
            let after = &text[number.len()..];
            if !after.starts_with('.') && !after.starts_with(')') {
                return None;
            }
        }
        return Some(Numbering::Decimal {
            depth: number.split('.').count(),
            rest: found.get(2).unwrap().as_str(),
        });
    }
    // (ai) "(i)" could be a letter or a roman one; it's roman when it isn't followed alphabetically by (j).
    if let Some(found) = ROMAN.captures(text)
        && found[1] != *"l"
    {
        return Some(Numbering::Roman {
            rest: found.get(2).unwrap().as_str(),
        });
    }
    if let Some(found) = LETTER.captures(text) {
        return Some(Numbering::Letter {
            rest: found.get(3).unwrap().as_str(),
        });
    }
    None
}

/// (ai) Splits "Definitions. The following terms…" into a heading and its text. A whole paragraph that is short and
/// has no sentence ending is a heading with no text of its own.
fn heading_and_text(rest: &str) -> (Option<String>, String) {
    static RUN_IN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([A-Z][^.:;]{0,60}?)[.:]\s+(\S.*)$").unwrap());

    let words = rest.split_whitespace().count();
    let ends_sentence = rest.ends_with(['.', ';', ',']);
    if words <= 8 && !ends_sentence {
        return (Some(clean_heading(rest)), String::new());
    }
    if let Some(found) = RUN_IN.captures(rest) {
        let phrase = &found[1];
        let capitalised = phrase
            .split_whitespace()
            .filter(|word| word.len() > 3)
            .all(|word| word.starts_with(|c: char| c.is_uppercase()));
        if phrase.split_whitespace().count() <= 6 && capitalised {
            return (Some(clean_heading(phrase)), found[2].to_string());
        }
    }
    (None, rest.to_string())
}

fn clean_heading(text: &str) -> String {
    text.trim().trim_end_matches(['.', ':']).trim().to_string()
}

fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// (ai) Builds the tree. A clause goes under the nearest clause above it that sits higher; a plain paragraph joins
/// the clause it follows, or the top level before the first clause (a preamble or recitals).
fn structure(paragraphs: Vec<Paragraph>) -> (Option<String>, Vec<Block>) {
    let mut title = None;
    let mut top: Vec<Block> = Vec::new();
    // (ai) The open clauses, outermost first: each one's depth and its path of child indexes from the top level.
    let mut open: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut last_decimal = 0usize;
    let mut last_letter: Option<usize> = None;
    let mut next_id = 0usize;
    let mut id = || {
        next_id += 1;
        format!("imported-{next_id}")
    };

    for (index, paragraph) in paragraphs.into_iter().enumerate() {
        let text = paragraph.text;
        let before_any_clause = open.is_empty() && top.iter().all(|block| block.kind != BlockKind::Clause);
        if title.is_none()
            && before_any_clause
            && (paragraph.title || (index == 0 && text.split_whitespace().count() <= 12 && numbering(&text).is_none()))
        {
            title = Some(clean_heading(&text));
            continue;
        }

        let placed = if let Some(level) = paragraph.heading {
            let rest = match numbering(&text) {
                Some(Numbering::Decimal { rest, .. } | Numbering::Letter { rest } | Numbering::Roman { rest }) => rest,
                None => text.as_str(),
            };
            last_decimal = level;
            last_letter = None;
            Some((level, Some(clean_heading(rest)), String::new()))
        } else {
            match numbering(&text) {
                Some(Numbering::Decimal { depth, rest }) => {
                    last_decimal = depth;
                    last_letter = None;
                    let (heading, body) = heading_and_text(rest);
                    Some((depth, heading, body))
                }
                Some(Numbering::Letter { rest }) => {
                    let depth = last_decimal + 1;
                    last_letter = Some(depth);
                    Some((depth, None, rest.to_string()))
                }
                Some(Numbering::Roman { rest }) => {
                    let depth = last_letter.unwrap_or(last_decimal) + 1;
                    Some((depth, None, rest.to_string()))
                }
                None => paragraph.list.map(|level| {
                    let depth = level + 1;
                    let (heading, body) = heading_and_text(&text);
                    (depth, heading, body)
                }),
            }
        };

        match placed {
            Some((depth, heading, body)) => {
                let depth = depth.max(1);
                while open.last().is_some_and(|(open_depth, _)| *open_depth >= depth) {
                    open.pop();
                }
                let clause = Block {
                    id: id(),
                    kind: BlockKind::Clause,
                    heading: heading.filter(|heading| !heading.is_empty()),
                    content: text_spans(&body),
                    children: Vec::new(),
                    amends: None,
                };
                let path = push(&mut top, open.last().map(|(_, path)| path.as_slice()), clause);
                open.push((depth, path));
            }
            None => {
                if let Some((_, path)) = open.last()
                    && let Some(clause) = at(&mut top, path)
                    && clause.heading.is_some()
                    && clause.content.is_empty()
                    && clause.children.is_empty()
                {
                    clause.content = text_spans(&text);
                    continue;
                }
                let block = Block {
                    id: id(),
                    kind: BlockKind::Paragraph,
                    heading: None,
                    content: text_spans(&text),
                    children: Vec::new(),
                    amends: None,
                };
                push(&mut top, open.last().map(|(_, path)| path.as_slice()), block);
            }
        }
    }

    let mut blocks = vec![Block {
        id: "title".to_string(),
        kind: BlockKind::Title,
        heading: None,
        content: text_spans(title.as_deref().unwrap_or("Imported agreement")),
        children: Vec::new(),
        amends: None,
    }];
    blocks.extend(top);

    // (ai) A tree the compiler refuses (it shouldn't happen) falls back to plain paragraphs, so nothing is lost.
    if blocks::compile(&blocks).is_err() {
        blocks = flatten(blocks);
    }

    (title, blocks)
}

fn push(top: &mut Vec<Block>, parent: Option<&[usize]>, block: Block) -> Vec<usize> {
    let Some(parent) = parent else {
        top.push(block);
        return vec![top.len() - 1];
    };
    let mut siblings = &mut *top;
    for &step in parent {
        siblings = &mut siblings[step].children;
    }
    siblings.push(block);
    let mut path = parent.to_vec();
    path.push(siblings.len() - 1);
    path
}

fn at<'a>(top: &'a mut [Block], path: &[usize]) -> Option<&'a mut Block> {
    let (first, rest) = path.split_first()?;
    let mut block = top.get_mut(*first)?;
    for &step in rest {
        block = block.children.get_mut(step)?;
    }
    Some(block)
}

fn text_spans(text: &str) -> Vec<Span> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![Span::Text { text: text.to_string() }]
    }
}

fn flatten(blocks: Vec<Block>) -> Vec<Block> {
    let mut out = Vec::new();
    for mut block in blocks {
        let children = std::mem::take(&mut block.children);
        if block.kind != BlockKind::Title {
            let heading = block.heading.take();
            let mut text = heading.map(|heading| format!("{heading}. ")).unwrap_or_default();
            for span in &block.content {
                if let Span::Text { text: part } = span {
                    text.push_str(part);
                }
            }
            block.kind = BlockKind::Paragraph;
            block.content = text_spans(text.trim());
        }
        out.push(block);
        out.extend(flatten(children));
    }
    out
}
