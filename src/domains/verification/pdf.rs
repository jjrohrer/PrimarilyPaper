//! (ai) A printout as a PDF made on the server. The agreement pages are just the agreement; every footer names the
//! title, version and page, with the full text fingerprint on a second line. A signed copy adds a signature page that
//! names only the agreement and version, and every copy ends with "About this copy": what was signed (the text
//! fingerprint), who signed it (the signature record and its fingerprint) and how to check both.
//!
//! The exact canonical text is attached inside the PDF (the file whose `shasum -a 256` is the text fingerprint), and
//! so is the signature record on a signed copy. The text fingerprint is also in the metadata (`sha256:…` and
//! `verify:…` keywords), so the PDF can be checked on its own: by hand, on the verify page, or with `check_pdf.py`.

mod redline;

pub use redline::render as render_redline;

use std::sync::LazyLock;

use krilla::color::rgb;
use krilla::configure::{Accessibility, ConfigurationBuilder};
use krilla::destination::XyzDestination;
use krilla::embed::{AssociationKind, EmbeddedFile, MimeType};
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::{DateTime, Metadata};
use krilla::outline::{Outline, OutlineNode};
use krilla::page::PageSettings;
use krilla::paint::Fill;
use krilla::surface::Surface;
use krilla::tagging::{
    Artifact, ArtifactType, ContentTag, Identifier, SpanTag, TableHeaderScope, Tag, TagGroup, TagKind, TagTree,
};
use krilla::text::{Font, TextDirection};
use krilla::{Data, Document, SerializeSettings};
use laravel::time::{Dates, Timestamp};
use std::num::NonZeroU16;

use super::PrintoutDto;
use crate::domains::documents::blocks::{
    BlockKind, CHANGES_INTRO, Effect, ResolvedSpan, SectionDto, table_rows, titled,
};
use crate::domains::hashing::FingerprintDto;

const WIDTH: f32 = 612.0;
const HEIGHT: f32 = 792.0;
const LEFT: f32 = 72.0;
const RIGHT: f32 = WIDTH - 72.0;
const TOP: f32 = 64.0;
const BOTTOM: f32 = HEIGHT - 72.0;
const BODY: f32 = 10.5;

/// (ai) The brand's type, as on the site: Instrument Sans for the text and headings, Instrument Serif italic for
/// typed signatures, and a monospace face for hashes. DejaVu stands in for any character a brand font lacks.
#[derive(Clone, Copy, PartialEq)]
enum Face {
    Text,
    Strong,
    Signature,
    Mono,
}

struct Typeface {
    font: Font,
    shaper: rustybuzz::Face<'static>,
}

impl Typeface {
    fn load(bytes: &'static [u8]) -> Self {
        Self {
            font: Font::new(Data::from(bytes), 0).expect("(ai) bundled fonts load"),
            shaper: rustybuzz::Face::from_slice(bytes, 0).expect("(ai) bundled fonts parse"),
        }
    }

    fn has(&self, c: char) -> bool {
        c.is_whitespace() || self.shaper.glyph_index(c).is_some_and(|glyph| glyph.0 != 0)
    }

    /// (ai) The width of `text` as krilla will draw it: shaped, so kerning counts.
    fn measure(&self, text: &str, size: f32) -> f32 {
        let mut buffer = rustybuzz::UnicodeBuffer::new();
        buffer.push_str(text);
        buffer.guess_segment_properties();
        let shaped = rustybuzz::shape(&self.shaper, &[], buffer);
        let units: i32 = shaped.glyph_positions().iter().map(|position| position.x_advance).sum();
        units as f32 / self.shaper.units_per_em() as f32 * size
    }
}

/// (ai) Each face as (brand font, fallback font), in `Face` order.
static FONTS: LazyLock<[(Typeface, Typeface); 4]> = LazyLock::new(|| {
    [
        (
            Typeface::load(include_bytes!("../../../resources/fonts/InstrumentSans-Regular.ttf")),
            Typeface::load(dejavu::sans::regular()),
        ),
        (
            Typeface::load(include_bytes!("../../../resources/fonts/InstrumentSans-SemiBold.ttf")),
            Typeface::load(dejavu::sans::bold()),
        ),
        (
            Typeface::load(include_bytes!("../../../resources/fonts/InstrumentSerif-Italic.ttf")),
            Typeface::load(dejavu::serif::italic()),
        ),
        (
            Typeface::load(dejavu::sans_mono::regular()),
            Typeface::load(dejavu::sans_mono::regular()),
        ),
    ]
});

impl Face {
    /// (ai) The font that draws `c`: the brand font when it has the character, otherwise the fallback.
    fn for_char(self, c: char) -> &'static Typeface {
        let (brand, fallback) = &FONTS[self as usize];
        if brand.has(c) { brand } else { fallback }
    }

    fn width(self, text: &str, size: f32) -> f32 {
        self.runs(text, size)
            .last()
            .map_or(0.0, |(x, typeface, run)| x + typeface.measure(run, size))
    }

    /// (ai) `text` cut into runs that one font draws, each with its x offset from the start.
    fn runs(self, text: &str, size: f32) -> Vec<(f32, &'static Typeface, String)> {
        let mut runs: Vec<(f32, &'static Typeface, String)> = Vec::new();
        for c in text.chars() {
            let typeface = self.for_char(c);
            match runs.last_mut() {
                Some((_, current, run)) if std::ptr::eq(*current, typeface) => run.push(c),
                _ => runs.push((0.0, typeface, c.to_string())),
            }
        }
        let mut x = 0.0;
        for (offset, typeface, run) in &mut runs {
            *offset = x;
            x += typeface.measure(run, size);
        }
        runs
    }
}

type Colour = (u8, u8, u8);
const INK: Colour = (28, 25, 23);
const MUTED: Colour = (120, 113, 108);
const AMBER: Colour = (180, 83, 9);
const RULE: Colour = (214, 211, 209);
const SHADE: Colour = (245, 245, 244);

enum Op {
    Text {
        x: f32,
        y: f32,
        face: Face,
        size: f32,
        colour: Colour,
        text: String,
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        colour: Colour,
    },
}

/// (ai) A word in a paragraph and how it's set.
#[derive(Clone)]
struct Word {
    face: Face,
    colour: Colour,
    text: String,
    mark: Mark,
    /// (ai) No space before it (a comma added after a word, in a redline).
    tight: bool,
}

/// (ai) How a redline marks a word; plain text has none.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    None,
    Added,
    Removed,
}

/// (ai) Words as a screen reader or a search hears them.
fn said(words: &[Word]) -> String {
    let mut text = String::new();
    for word in words {
        if !text.is_empty() && !word.tight {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    text
}

/// (ai) Words cut into lines `limit` wide, each word with its place in the line. Words with no space between them stay
/// together, unless they're wider than a whole line.
fn lay(words: &[Word], size: f32, limit: f32) -> Vec<Vec<(f32, &Word)>> {
    let space = Face::Text.width(" ", size);
    let mut lines: Vec<Vec<(f32, &Word)>> = Vec::new();
    let mut end = 0.0;
    for (at, word) in words.iter().enumerate() {
        let own = word.face.width(&word.text, size);
        let together = own
            + words[at + 1..]
                .iter()
                .take_while(|next| next.tight)
                .map(|next| next.face.width(&next.text, size))
                .sum::<f32>();
        let needed = if word.tight || together > limit { own } else { together };
        let start = if word.tight { end } else { end + space };
        match lines.last_mut() {
            Some(line) if start + needed <= limit => {
                line.push((start, word));
                end = start + own;
            }
            _ => {
                lines.push(vec![(0.0, word)]);
                end = own;
            }
        }
    }
    lines
}

/// (ai) What a run of content is, for the PDF's tag tree (A11Y-38): the agreement's title, a heading, a paragraph,
/// or decoration (rules, boxes, colour chips, the randomart, the QR code) that a screen reader skips.
#[derive(Clone, Copy, PartialEq)]
enum Role {
    Heading(u16),
    Paragraph,
    /// (ai) A table cell: which table and row it's in, and whether it heads its column.
    Cell {
        table: usize,
        row: usize,
        head: bool,
    },
    Decoration,
}

/// (ai) Lays content out top to bottom, starting a new page whenever the next thing wouldn't fit. Everything drawn
/// belongs to the current block, and each block has a role; the tag tree is built from the blocks in order.
struct Pager {
    pages: Vec<Vec<(usize, Op)>>,
    y: f32,
    blocks: Vec<(Role, String)>,
    /// (ai) The current block was just started for the next paragraph to join (a title, a step number).
    leading: bool,
    /// (ai) Each heading with where it starts (page, y), for the PDF's outline.
    headings: Vec<(u16, String, usize, f32)>,
}

impl Pager {
    fn new() -> Self {
        Self {
            pages: vec![Vec::new()],
            y: TOP,
            blocks: vec![(Role::Decoration, String::new())],
            leading: false,
            headings: Vec::new(),
        }
    }

    /// (ai) Starts a block for what's drawn next (a heading, a label, a decoration).
    fn start(&mut self, role: Role, text: &str) {
        if let Role::Heading(level) = role {
            self.headings
                .push((level, text.to_string(), self.pages.len() - 1, self.y));
        }
        self.blocks.push((role, text.to_string()));
        self.leading = false;
    }

    /// (ai) Starts a block that the next paragraph continues (a step number, then its text; the title).
    fn lead(&mut self, role: Role, text: &str) {
        self.start(role, text);
        self.leading = true;
    }

    /// (ai) Starts the next thing at the top of a new page (unless the current one is still empty).
    fn new_page(&mut self) {
        if !self.pages.last().is_some_and(Vec::is_empty) {
            self.pages.push(Vec::new());
        }
        self.y = TOP;
    }

    fn push(&mut self, op: Op) {
        let block = self.blocks.len() - 1;
        self.pages
            .last_mut()
            .expect("(ai) there is always a page")
            .push((block, op));
    }

    fn room(&mut self, height: f32) {
        if self.y + height > BOTTOM {
            self.pages.push(Vec::new());
            self.y = TOP;
        }
    }

    fn text(&mut self, x: f32, face: Face, size: f32, colour: Colour, text: &str) {
        let y = self.y + size;
        self.push(Op::Text {
            x,
            y,
            face,
            size,
            colour,
            text: text.to_string(),
        });
    }

    /// (ai) Wraps words to the width between `left` and `right`; `size` sets the type and the line height.
    fn paragraph(&mut self, words: Vec<Word>, size: f32, left: f32, right: f32) {
        self.headed_paragraph(words, None, size, left, right);
    }

    /// (ai) A paragraph whose first `heading.1` words are a section's number and title ("4. Confidentiality."): they
    /// are tagged as a heading of level `heading.0` and the rest as a paragraph, though they share a line, so a
    /// screen reader can move section by section (A11Y-38 follow-up).
    fn headed_paragraph(&mut self, words: Vec<Word>, heading: Option<(u16, usize)>, size: f32, left: f32, right: f32) {
        let joined = |from: usize, to: usize| said(&words[from.min(words.len())..to.min(words.len())]);
        let body_from = match heading {
            Some((level, count)) => {
                self.leading = false;
                self.start(Role::Heading(level), joined(0, count).trim_end_matches('.'));
                Some(count)
            }
            None => {
                if self.leading {
                    self.leading = false;
                } else {
                    self.start(Role::Paragraph, &joined(0, words.len()));
                }
                None
            }
        };
        let body_text = body_from.map(|from| joined(from, words.len()));
        let mut body_started = false;
        let leading = size * 1.45;
        let lines = lay(&words, size, right - left);
        let mut index = 0;
        // (ai) A short paragraph (a signature record, a checking step) stays on one page.
        if lines.len() <= 3 {
            self.room(leading * lines.len() as f32);
        }
        for line in lines {
            self.room(leading);
            let count = line.len();
            let split = body_from.map_or(0, |from| from.saturating_sub(index).min(count));
            index += count;
            self.runs(left, &line[..split], size);
            if split < count {
                if body_from.is_some() && !body_started {
                    body_started = true;
                    self.start(Role::Paragraph, body_text.as_deref().unwrap_or(""));
                }
                self.runs(left, &line[split..], size);
            }
            self.y += leading;
        }
    }
}

impl Pager {
    /// (ai) Part of a line. Words set alike go out as one run with real spaces, so text copied or read aloud from the PDF
    /// has its spaces ("Acme, Inc.", not "Acme,Inc."; A11Y-38). A redline's added words are underlined and its removed
    /// words struck through.
    fn runs(&mut self, left: f32, line: &[(f32, &Word)], size: f32) {
        let mut runs: Vec<(f32, Word)> = Vec::new();
        for (x, word) in line {
            match runs.last_mut() {
                Some((_, run)) if run.face == word.face && run.colour == word.colour && run.mark == word.mark => {
                    if !word.tight {
                        run.text.push(' ');
                    }
                    run.text.push_str(&word.text);
                }
                _ => runs.push((*x, (*word).clone())),
            }
        }
        for (x, run) in runs {
            self.text(left + x, run.face, size, run.colour, &run.text);
            let baseline = self.y + size;
            let y = match run.mark {
                Mark::None => continue,
                Mark::Added => baseline + size * 0.12,
                Mark::Removed => baseline - size * 0.3,
            };
            self.push(Op::Rect {
                x: left + x,
                y,
                w: run.face.width(&run.text, size),
                h: 0.7,
                colour: run.colour,
            });
        }
    }
}

const CELL: f32 = 9.5;
const CELL_PAD: f32 = 5.0;

impl Pager {
    /// (ai) A table across the space from `left` to the right margin: columns sized to their contents, text wrapped in
    /// its cell, rows kept whole, and the header row repeated at the top of each page it runs onto.
    fn table(&mut self, rows: &[Vec<Vec<Word>>], left: f32) {
        let columns = rows.first().map_or(0, Vec::len);
        if columns == 0 {
            return;
        }
        let table = self.blocks.len();
        let space = Face::Text.width(" ", CELL);
        let natural = |cell: &[Word]| {
            cell.iter()
                .map(|word| word.face.width(&word.text, CELL) + if word.tight { 0.0 } else { space })
                .sum::<f32>()
        };
        let across = RIGHT - left;
        let wanted: Vec<f32> = (0..columns)
            .map(|column| {
                let widest = rows.iter().map(|row| natural(&row[column])).fold(0.0, f32::max);
                // (ai) A long column wraps rather than squeezing the short ones beside it...
                (widest + 2.0 * CELL_PAD + 1.0).clamp(40.0, across * 0.6)
            })
            .collect();
        let total: f32 = wanted.iter().sum();
        let widths: Vec<f32> = wanted.iter().map(|width| width * across / total).collect();
        let leading = CELL * 1.4;
        let fitted: Vec<Vec<Vec<Word>>> = rows
            .iter()
            .map(|row| {
                row.iter()
                    .zip(&widths)
                    .map(|(cell, width)| fit(cell, width - 2.0 * CELL_PAD))
                    .collect()
            })
            .collect();
        let laid: Vec<Vec<Lines>> = fitted
            .iter()
            .map(|row| {
                row.iter()
                    .zip(&widths)
                    .map(|(cell, width)| lay(cell, CELL, width - 2.0 * CELL_PAD))
                    .collect()
            })
            .collect();
        let height = |cells: &[Lines], from: usize, lines: usize| {
            let most = cells
                .iter()
                .map(|cell| cell.len().saturating_sub(from))
                .max()
                .unwrap_or(0);
            most.min(lines).max(1) as f32 * leading + 2.0 * CELL_PAD
        };
        let header = height(&laid[0], 0, usize::MAX);
        // (ai) The header never sits alone at the foot of a page.
        self.room(header + laid.get(1).map_or(0.0, |row| height(row, 0, 4)));
        self.start(Role::Decoration, "");
        self.rule(left, across);
        for (at, cells) in laid.iter().enumerate() {
            let mut from = 0;
            let most = cells.iter().map(Vec::len).max().unwrap_or(1).max(1);
            while from < most {
                let whole = height(cells, from, usize::MAX);
                if self.y + whole > BOTTOM {
                    self.new_page();
                    self.start(Role::Decoration, "");
                    self.rule(left, across);
                    if at > 0 && header < (BOTTOM - TOP) / 3.0 {
                        self.row(&laid[0], &widths, left, (0, usize::MAX), None, true);
                    }
                }
                // (ai) Only a row taller than a page is split.
                let fits = (((BOTTOM - self.y - 2.0 * CELL_PAD) / leading) as usize).max(1);
                let lines = fits.min(most - from);
                self.row(cells, &widths, left, (from, lines), Some((table, at)), at == 0);
                from += lines;
            }
        }
        self.y += 8.0;
    }

    /// (ai) One row: its cells' lines `part.0..` (at most `part.1`), a line under it and between its columns. `place`
    /// is its table and row for the tag tree; None for a repeated header, which a screen reader skips.
    fn row(
        &mut self,
        cells: &[Lines],
        widths: &[f32],
        left: f32,
        part: (usize, usize),
        place: Option<(usize, usize)>,
        head: bool,
    ) {
        let leading = CELL * 1.4;
        let lines = cells
            .iter()
            .map(|cell| cell.len().saturating_sub(part.0).min(part.1))
            .max()
            .unwrap_or(0)
            .max(1);
        let height = lines as f32 * leading + 2.0 * CELL_PAD;
        let top = self.y;
        self.start(Role::Decoration, "");
        if head {
            self.push(Op::Rect {
                x: left,
                y: top,
                w: widths.iter().sum(),
                h: height,
                colour: SHADE,
            });
        }
        let mut x = left;
        for width in std::iter::once(&0.0).chain(widths) {
            x += width;
            self.push(Op::Rect {
                x: x - 0.25,
                y: top,
                w: 0.5,
                h: height,
                colour: RULE,
            });
        }
        let mut x = left;
        for (cell, width) in cells.iter().zip(widths) {
            if let Some((table, row)) = place {
                self.start(
                    Role::Cell { table, row, head },
                    &cell
                        .iter()
                        .map(|line| {
                            line.iter()
                                .map(|(_, word)| word.text.as_str())
                                .collect::<Vec<_>>()
                                .join(" ")
                        })
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
            self.y = top + CELL_PAD;
            for line in cell.iter().skip(part.0).take(part.1) {
                self.runs(x + CELL_PAD, line, CELL);
                self.y += leading;
            }
            x += width;
        }
        self.y = top + height;
        self.start(Role::Decoration, "");
        self.rule(left, widths.iter().sum());
    }

    fn rule(&mut self, left: f32, width: f32) {
        let y = self.y;
        self.push(Op::Rect {
            x: left,
            y: y - 0.25,
            w: width,
            h: 0.5,
            colour: RULE,
        });
    }
}

/// (ai) A cell's text, laid out line by line.
type Lines<'a> = Vec<Vec<(f32, &'a Word)>>;

/// (ai) A cell's words, any wider than the cell cut to fit.
fn fit(cell: &[Word], width: f32) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    for word in cell {
        if word.face.width(&word.text, CELL) <= width {
            out.push(word.clone());
            continue;
        }
        for (at, text) in split_long(&word.text, word.face, CELL, width).into_iter().enumerate() {
            out.push(Word {
                text,
                tight: word.tight || at > 0,
                ..word.clone()
            });
        }
    }
    out
}

/// (ai) Adds `more` to a line; punctuation that opens it (", signed …") sticks to the word before, with no space.
fn extend(line: &mut Vec<Word>, more: Vec<Word>) {
    let mut more = more.into_iter();
    if let Some(first) = more.next() {
        let split = first
            .text
            .find(|c: char| !matches!(c, ',' | '.' | ';' | ':' | ')'))
            .unwrap_or(first.text.len());
        match line.last_mut() {
            Some(last) if split > 0 => {
                last.text.push_str(&first.text[..split]);
                if split < first.text.len() {
                    line.push(Word {
                        text: first.text[split..].to_string(),
                        ..first
                    });
                }
            }
            _ => line.push(first),
        }
    }
    line.extend(more);
}

fn words(text: &str, face: Face, colour: Colour) -> Vec<Word> {
    text.split_whitespace()
        .flat_map(|word| split_long(word, face, BODY, RIGHT - LEFT - 40.0))
        .map(|text| Word {
            face,
            colour,
            text,
            mark: Mark::None,
            tight: false,
        })
        .collect()
}

/// (ai) A "word" too wide for a line (a hash, a long URL) is cut into pieces that fit.
fn split_long(word: &str, face: Face, size: f32, width: f32) -> Vec<String> {
    let mut pieces = vec![String::new()];
    for c in word.chars() {
        let current = pieces.last_mut().expect("(ai) never empty");
        if !current.is_empty() && face.width(current, size) + face.width(&c.to_string(), size) > width {
            pieces.push(String::new());
        }
        pieces.last_mut().expect("(ai) never empty").push(c);
    }
    pieces
}

/// (ai) The PDF bytes for a printout. The About page states the file's own size in bytes, which anyone can check;
/// the number is part of the file, so the file is made to be exactly the size it states.
pub fn render(printout: &PrintoutDto) -> laravel::Result<Vec<u8>> {
    // (ai) First stating a size with every digit in it (so the embedded font already holds every digit), then that size
    // plus a margin: the second file can't be larger than the first by more than compression noise, so it fits, and is
    // padded up to the stated size with newlines after %%EOF, which readers ignore. Two renders, the same bytes every
    // time for the same printout.
    let mut stated = render_stating(printout, 1_234_567_890)?.len() + 64;
    loop {
        let mut bytes = render_stating(printout, stated)?;
        if bytes.len() <= stated {
            bytes.resize(stated, b'\n');
            return Ok(bytes);
        }
        stated = bytes.len() + 64;
    }
}

/// (ai) Thousands separated, as Finder and Windows show a size in bytes.
pub fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn render_stating(printout: &PrintoutDto, file_bytes: usize) -> laravel::Result<Vec<u8>> {
    let mut pager = Pager::new();
    // (ai) The agreement on its own: no badges, just the text. The footer on every page says what it is. Small labels
    // (`PART_LABEL`) mark where the Cover Page, the Changes and the Standard Terms begin, and which sections a Change
    // affects; they're layout, not signed words, so the checkers skip exactly these.
    let standard = printout
        .canonical_text
        .lines()
        .any(|line| line.starts_with("Based on the "));
    let mut changed_by: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
    for section in &printout.sections {
        if let (Some(amends), Some(label)) = (&section.amends, &section.label) {
            changed_by
                .entry(amends.target.as_str())
                .or_default()
                .push(label.as_str());
        }
    }
    let mut part = "";
    for section in &printout.sections {
        let next = match section.kind {
            BlockKind::Field => "COVER PAGE",
            BlockKind::Change => "CHANGES",
            BlockKind::Clause if section.depth <= 1 => {
                if standard {
                    "STANDARD TERMS"
                } else {
                    "TERMS"
                }
            }
            _ => part,
        };
        if next != part && part != "STANDARD TERMS" && part != "TERMS" {
            part_label(&mut pager, next);
            part = next;
        }
        if let Some(changes) = changed_by.get(section.id.as_str()) {
            let indent = LEFT + section.depth.saturating_sub(1) as f32 * 18.0;
            pager.room(PART_LABEL + BODY * 2.0);
            pager.y += 2.0;
            pager.start(Role::Paragraph, &format!("Changed by {}", changes.join(", ")));
            pager.text(
                indent,
                Face::Strong,
                PART_LABEL,
                AMBER,
                &format!("CHANGED BY {}", changes.join(", ").to_uppercase()),
            );
            pager.y += PART_LABEL + 3.0;
        }
        section_text(&mut pager, section);
    }
    if let Some(signed) = &printout.signed {
        signature_page(&mut pager, printout, &signed.signers, &signed.seals);
    } else if !printout.pending.is_empty() {
        signature_page(&mut pager, printout, &printout.pending, &[]);
    }
    about_page(&mut pager, printout, file_bytes);

    let mut files = vec![EmbeddedFile {
        path: printout.text_name.clone(),
        mime_type: MimeType::new("text/plain"),
        description: Some(format!(
            "The exact text of {}, version {}. Its SHA-256 is {}.",
            printout.title, printout.version, printout.fingerprint.hash
        )),
        association_kind: AssociationKind::Source,
        data: Data::from(printout.canonical_text.as_bytes().to_vec()),
        modification_date: Some(date(printout.published_at)),
        compress: Some(false),
        location: None,
    }];
    if let Some((name, record)) = printout.signed.as_ref().and_then(|signed| signed.record_file.as_ref()) {
        files.push(EmbeddedFile {
            path: name.clone(),
            mime_type: MimeType::new("text/plain"),
            description: Some(format!(
                "The signature record: who signed the text with SHA-256 {}, and when. Its own SHA-256 is in the agreement's signing log.",
                printout.fingerprint.hash
            )),
            association_kind: AssociationKind::Supplement,
            data: Data::from(record.as_bytes().to_vec()),
            modification_date: printout.signed.as_ref().map(|signed| date(signed.completed_at)),
            compress: Some(false),
            location: None,
        });
    }

    write(
        pager,
        &format!("{} \u{b7} version {}", printout.title, printout.version),
        &format!("sha256 {}", printout.fingerprint.hash),
        metadata(printout),
        files,
    )
}

/// (ai) The laid-out pages as a PDF, with `footer` (and `code` under it, in small type) on every page.
fn write(
    mut pager: Pager,
    footer: &str,
    code: &str,
    metadata: Metadata,
    files: Vec<EmbeddedFile>,
) -> laravel::Result<Vec<u8>> {
    // (ai) PDF/UA-1: tagged (headings, paragraphs; decoration marked as such), and viewers show the document's title
    // rather than its file name (A11Y-38).
    let configuration = ConfigurationBuilder::new()
        .with_accessibility_validator(Accessibility::UA1)
        .finish()
        .map_err(|problem| laravel::Error::msg(format!("(ai) PDF configuration: {problem:?}")))?;
    let mut document = Document::new_with(SerializeSettings {
        configuration,
        ..SerializeSettings::default()
    });
    document.set_metadata(metadata);
    let mut leaves: Vec<Vec<Identifier>> = vec![Vec::new(); pager.blocks.len()];
    let headings = std::mem::take(&mut pager.headings);
    let total = pager.pages.len();
    for (index, ops) in pager.pages.into_iter().enumerate() {
        let mut page = document.start_page_with(
            PageSettings::from_wh(WIDTH, HEIGHT).ok_or_else(|| laravel::Error::msg("(ai) a page size"))?,
        );
        let mut surface = page.surface();
        // (ai) Each stretch of one block's text is one tagged run; rules, boxes and decoration are artifacts.
        let mut open: Option<usize> = None;
        for (block, op) in &ops {
            let decoration = matches!(op, Op::Rect { .. }) || pager.blocks[*block].0 == Role::Decoration;
            let wanted = (!decoration).then_some(*block);
            if open != wanted || decoration {
                if open.is_some() {
                    surface.end_tagged();
                }
                open = None;
                if let Some(block) = wanted {
                    leaves[block].push(surface.start_tagged(ContentTag::Span(SpanTag::empty())));
                    open = Some(block);
                } else {
                    surface.start_tagged(ContentTag::Artifact(Artifact::with_kind(ArtifactType::Layout)));
                }
            }
            draw(&mut surface, op);
            if decoration {
                surface.end_tagged();
            }
        }
        if open.is_some() {
            surface.end_tagged();
        }
        surface.start_tagged(ContentTag::Artifact(Artifact::with_kind(ArtifactType::Footer)));
        let size = 7.0;
        let page_number = format!("page {} of {total}", index + 1);
        let rule = Op::Rect {
            x: LEFT,
            y: HEIGHT - 54.0,
            w: RIGHT - LEFT,
            h: 0.5,
            colour: RULE,
        };
        draw(&mut surface, &rule);
        for (x, face, text) in [
            (LEFT, Face::Text, footer.to_string()),
            (RIGHT - Face::Text.width(&page_number, size), Face::Text, page_number),
        ] {
            draw(
                &mut surface,
                &Op::Text {
                    x,
                    y: HEIGHT - 44.0,
                    face,
                    size,
                    colour: MUTED,
                    text,
                },
            );
        }
        draw(
            &mut surface,
            &Op::Text {
                x: LEFT,
                y: HEIGHT - 34.0,
                face: Face::Mono,
                size: 6.5,
                colour: MUTED,
                text: code.to_string(),
            },
        );
        surface.end_tagged();
        surface.finish();
        page.finish();
    }
    // (ai) The tag tree: every block in reading order, as a heading or a paragraph.
    let mut tree = TagTree::new().with_lang(Some("en".to_string()));
    // (ai) Cells gather into their row, rows into their table, until something else follows.
    let mut cells: Option<OpenTable> = None;
    for ((role, text), ids) in pager.blocks.iter().zip(leaves) {
        if let Role::Cell { table, row, head } = *role {
            if cells.as_ref().is_some_and(|open| open.table != table)
                && let Some(done) = cells.take()
            {
                tree.push(done.finish());
            }
            cells.get_or_insert_with(|| OpenTable::new(table)).cell(row, head, ids);
            continue;
        }
        if ids.is_empty() {
            continue;
        }
        if let Some(done) = cells.take() {
            tree.push(done.finish());
        }
        let tag: TagKind = match role {
            Role::Heading(level) => {
                Tag::Hn(NonZeroU16::new(*level).unwrap_or(NonZeroU16::MIN), Some(text.clone())).into()
            }
            Role::Paragraph | Role::Cell { .. } | Role::Decoration => Tag::P.into(),
        };
        let mut group = TagGroup::new(tag);
        for id in ids {
            group.push(id);
        }
        tree.push(group);
    }
    if let Some(done) = cells.take() {
        tree.push(done.finish());
    }
    document.set_tag_tree(tree);
    // (ai) Bookmarks for the title, each part and each page of the About section (PDF/UA asks for an outline).
    let mut outline = Outline::new();
    let mut top: Option<OutlineNode> = None;
    for (level, text, page, y) in headings {
        // (ai) Sub-section headings are tagged for screen readers, but bookmarks stop at top-level sections.
        if level > 3 {
            continue;
        }
        let node = OutlineNode::new(text, XyzDestination::new(page, Point::from_xy(LEFT, y)));
        if level <= 2 {
            if let Some(done) = top.take() {
                outline.push_child(done);
            }
            top = Some(node);
        } else if let Some(parent) = top.as_mut() {
            parent.push_child(node);
        } else {
            outline.push_child(node);
        }
    }
    if let Some(done) = top {
        outline.push_child(done);
    }
    document.set_outline(outline);
    for file in files {
        document.embed_file(file);
    }

    document
        .finish()
        .map_err(|error| laravel::Error::msg(format!("(ai) the PDF couldn't be written: {error:?}")))
}

/// (ai) A table's tags while its cells arrive in order.
struct OpenTable {
    table: usize,
    rows: Vec<(usize, TagGroup)>,
    group: TagGroup,
}

impl OpenTable {
    fn new(table: usize) -> Self {
        Self {
            table,
            rows: Vec::new(),
            group: TagGroup::new(Tag::Table),
        }
    }

    fn cell(&mut self, row: usize, head: bool, ids: Vec<Identifier>) {
        if self.rows.last().is_none_or(|(last, _)| *last != row) {
            self.rows.push((row, TagGroup::new(Tag::TR)));
        }
        let tag: TagKind = if head {
            Tag::TH(TableHeaderScope::Column).into()
        } else {
            Tag::TD.into()
        };
        let mut cell = TagGroup::new(tag);
        for id in ids {
            cell.push(id);
        }
        if let Some((_, group)) = self.rows.last_mut() {
            group.push(cell);
        }
    }

    fn finish(mut self) -> TagGroup {
        for (_, row) in self.rows {
            self.group.push(row);
        }
        self.group
    }
}

/// (ai) A page of signatures that stands on its own: the agreement and version they sign, then each signature. How
/// to check them is on the last page, and the footer carries the text fingerprint.
fn signature_page(
    pager: &mut Pager,
    printout: &PrintoutDto,
    signers: &[crate::domains::signing::SignerDto],
    seals: &[crate::domains::signing::SealDto],
) {
    pager.new_page();
    pager.start(Role::Heading(2), "Signatures");
    pager.text(LEFT, Face::Strong, 16.0, INK, "Signatures");
    pager.y += 26.0;
    let mut line = words("By signing below, each party agrees to enter into", Face::Text, INK);
    line.extend(words(
        &format!("{}, version {},", printout.title, printout.version),
        Face::Strong,
        INK,
    ));
    line.extend(words("as of its Effective Date.", Face::Text, INK));
    pager.paragraph(line, BODY, LEFT, RIGHT);
    pager.y += 18.0;
    for signer in signers {
        pager.room(90.0);
        let party = match &signer.organization {
            Some(organization) => format!("{} \u{b7} {organization}", signer.party),
            None => signer.party.clone(),
        };
        pager.start(Role::Paragraph, &party);
        pager.text(LEFT, Face::Strong, 9.0, MUTED, &party);
        pager.y += 16.0;
        pager.text(
            LEFT + 8.0,
            Face::Signature,
            24.0,
            INK,
            signer.signed_name.as_deref().unwrap_or(""),
        );
        pager.y += 30.0;
        let y = pager.y;
        pager.push(Op::Rect {
            x: LEFT,
            y,
            w: 260.0,
            h: 0.6,
            colour: INK,
        });
        pager.y += 5.0;
        let mut details = signer.name.clone();
        if let Some(title) = &signer.title {
            details.push_str(&format!(", {title}"));
        }
        if let Some(at) = signer.signed_at {
            details.push_str(&format!(" \u{b7} signed {}", when(at)));
        }
        pager.paragraph(words(&details, Face::Text, MUTED), 8.5, LEFT, RIGHT);
        if let Some(address) = &signer.notice_address {
            pager.paragraph(
                words(&format!("Notices to: {address}"), Face::Text, MUTED),
                8.5,
                LEFT,
                RIGHT,
            );
        }
        if let Some(seal) = seals.iter().find(|seal| seal.signer_id == signer.id) {
            pager.text(LEFT, Face::Mono, 6.5, MUTED, &format!("seal {}", seal.seal));
            pager.y += 10.0;
        }
        pager.y += 14.0;
    }
}

/// (ai) The last page, independent of everything above it: what was signed (the text fingerprint), who signed it (the
/// signature record and its fingerprint), and how anyone can check both without trusting this page.
fn about_page(pager: &mut Pager, printout: &PrintoutDto, file_bytes: usize) {
    const WHAT: Colour = (55, 48, 163);
    const WHO: Colour = (4, 120, 87);
    const CHECK: Colour = (87, 83, 78);
    let inner = LEFT + 12.0;
    pager.new_page();
    pager.start(Role::Heading(2), "About this copy");
    pager.text(LEFT, Face::Strong, 16.0, INK, "About this copy");
    pager.y += 26.0;
    pager.paragraph(
        words(
            "This page describes the document above. It stands on its own: it says what was signed, who signed it, and how to check both without trusting this page.",
            Face::Text,
            MUTED,
        ),
        9.0,
        LEFT,
        RIGHT,
    );
    pager.y += 10.0;

    let top = boxed_heading(pager, "1 \u{b7} What was signed", WHAT);
    let mut line = words(
        &format!("{}, version {}", printout.title, printout.version),
        Face::Strong,
        INK,
    );
    extend(
        &mut line,
        words(
            &format!(
                ", published {} (UTC). Tucked inside this PDF is a plain-text copy of the agreement, which is what the fingerprint is calculated from; if these pages ever say something different, the plain-text copy is what was signed. Its SHA-256, the text fingerprint:",
                day(printout.published_at)
            ),
            Face::Text,
            INK,
        ),
    );
    pager.paragraph(line, 9.0, inner, RIGHT);
    pager.y += 4.0;
    fingerprint(pager, &printout.fingerprint, inner);
    if let Some(check) = &printout.standard_check {
        // (ai) The second, independent check: the Standard Terms block, cut from the plain-text copy by a fixed rule,
        // against the published standard's fingerprint, pinned to the publisher's file at a commit.
        pager.y += 4.0;
        let commit: String = check.source_commit.chars().take(12).collect();
        // (ai) A source not yet forked to GitHub has no commit to pin (`templates::PENDING_SOURCE`).
        let pinned = if check.source_commit == crate::domains::templates::PENDING_SOURCE {
            format!("{}; its copy on GitHub is pending", check.source_file)
        } else {
            format!("{} at commit {commit}", check.source_file)
        };
        let line = if check.matches {
            format!(
                "\u{2713} The Standard Terms are word for word {}, as converted from {} ({pinned}). Their SHA-256 is {}. Everything this agreement does differently is on the Cover Page and in the Changes.",
                check.name, check.source_url, check.expected
            )
        } else {
            format!(
                "\u{2717} The Standard Terms differ from {} as published (expected SHA-256 {}). Read them closely.",
                check.name, check.expected
            )
        };
        pager.paragraph(
            words(&line, if check.matches { Face::Text } else { Face::Strong }, INK),
            9.0,
            inner,
            RIGHT,
        );
    }
    close_box(pager, top, WHAT);

    let colour = if printout.signed.is_some() { WHO } else { CHECK };
    let top = boxed_heading(
        pager,
        if printout.signed.is_some() {
            "2 \u{b7} Who signed it"
        } else {
            "2 \u{b7} Not signed"
        },
        colour,
    );
    match &printout.signed {
        Some(signed) => {
            // (ai) In the order they signed, with each one's key and seal, so the chain can be redone from here.
            for seal in &signed.seals {
                let Some(signer) = signed.signers.iter().find(|signer| signer.id == seal.signer_id) else {
                    continue;
                };
                let mut line = words(&signer.name, Face::Strong, INK);
                let side = match &signer.organization {
                    Some(organization) => format!("for {organization} ({})", signer.party),
                    None => format!("for {}", signer.party),
                };
                extend(&mut line, words(&side, Face::Text, INK));
                extend(&mut line, words(&format!(", signed {}", seal.signed_at), Face::Text, INK));
                pager.room(40.0);
                pager.lead(Role::Paragraph, &signer.name);
                pager.text(inner, Face::Text, 9.0, INK, "\u{2022}");
                pager.paragraph(line, 9.0, inner + 10.0, RIGHT);
                pager.text(inner + 10.0, Face::Mono, 6.5, MUTED, &format!("key  {}", seal.key));
                pager.y += 9.0;
                pager.text(inner + 10.0, Face::Mono, 6.5, MUTED, &format!("seal {}", seal.seal));
                pager.y += 13.0;
            }
            pager.paragraph(
                words(
                    "Each seal folds the one before it (the first folds the text fingerprint) with the signer's key and the time they signed. The last seal is the signed fingerprint: it exists only for this text, signed by these people, in this order.",
                    Face::Text,
                    INK,
                ),
                9.0,
                inner,
                RIGHT,
            );
            if let Some(last) = signed.seals.last() {
                pager.y += 2.0;
                pager.text(inner, Face::Mono, 8.0, colour, &last.seal);
                pager.y += 14.0;
            }
            let record = match (&signed.record_file, signed.record_number, &signed.record_hash) {
                (Some((name, _)), Some(number), Some(hash)) => format!(
                    "The signature record lists the same people. It's attached as \u{201c}{name}\u{201d}, is record {number} in this agreement's signing log, and its SHA-256 (the record fingerprint) is {hash}."
                ),
                _ => "The signature record lists the same people.".to_string(),
            };
            pager.paragraph(words(&record, Face::Text, MUTED), 8.5, inner, RIGHT);
        }
        None => pager.paragraph(
            words(
                &format!(
                    "Nobody has signed this copy. It is version {} as published. A signed copy of the same version has the same text fingerprint, plus a signature page and a record fingerprint.",
                    printout.version
                ),
                Face::Text,
                INK,
            ),
            9.0,
            inner,
            RIGHT,
        ),
    }
    close_box(pager, top, colour);

    let top = boxed_heading(pager, "3 \u{b7} Check it yourself", CHECK);
    let qr_size = 78.0;
    let qr_top = pager.y;
    let steps_right = RIGHT - qr_size - 12.0;
    let checker = printout
        .verify_url
        .rsplit_once("/verify/")
        .map_or(String::new(), |(base, _)| format!("{base}/verify/check_pdf.py"));
    let mut steps = vec![format!(
        "Scan the code or visit {}, and drop this PDF on that page. Without uploading the file, it checks the plain-text copy inside against the fingerprint, and that this exact file is one we issued, which vouches for what these pages look like.",
        printout.verify_url
    )];
    steps.push(format!(
        "A quick check anyone can do: this PDF file is exactly {} bytes. Your computer shows the size in bytes (on a Mac, Get Info; on Windows, Properties). A different number means it isn't the file we made: it was re-saved, printed again or edited. The same number is a good sign, not proof; the page above is the proof.",
        grouped(file_bytes)
    ));
    steps.push(if printout.signed.is_some() {
        format!(
            "The same page names version {} and lists this signing, with the signed fingerprint above.",
            printout.version
        )
    } else {
        format!(
            "The same page names version {} and says whether it has been signed.",
            printout.version
        )
    });
    let files = if printout.signed.is_some() {
        format!("\u{201c}{}\u{201d} and the signature record", printout.text_name)
    } else {
        format!("\u{201c}{}\u{201d}", printout.text_name)
    };
    steps.push(format!(
        "Advanced, without our website: save {files} from Adobe Reader's paperclip (Attachments) panel, or by opening this PDF in Firefox or Chrome (as of this writing, Mac Preview doesn't show these attachments). Run shasum -a 256 on each: the text must give the text fingerprint{}. Or run check_pdf.py, a short open-source script that does all of this: download it from {checker}, or read its source on GitHub at {}.",
        if printout.signed.is_some() {
            ", the record the record fingerprint. To redo the seals: a signer key is the SHA-256 of their email address, and each seal is printf '%s\\n%s\\n%s\\n' PREVIOUS KEY TIME | shasum -a 256, starting from the text fingerprint; the last must be the signed fingerprint"
        } else {
            ""
        },
        super::CHECKER_SOURCE
    ));
    for (index, step) in steps.iter().enumerate() {
        pager.lead(Role::Paragraph, step);
        pager.text(inner, Face::Text, 9.0, INK, &format!("{}.", index + 1));
        pager.paragraph(words(step, Face::Text, INK), 9.0, inner + 14.0, steps_right);
        pager.y += 3.0;
    }
    pager.start(Role::Decoration, "");
    qr(pager, &printout.verify_url, RIGHT - qr_size, qr_top - 4.0, qr_size);
    pager.y = pager.y.max(qr_top + qr_size);
    close_box(pager, top, CHECK);
}

/// (ai) Starts a section of the last page: its heading in the section's colour. Returns where the section began.
fn boxed_heading(pager: &mut Pager, heading: &str, colour: Colour) -> (usize, f32) {
    pager.room(90.0);
    pager.y += 8.0;
    let start = (pager.pages.len(), pager.y);
    pager.start(Role::Heading(3), heading);
    pager.text(LEFT + 12.0, Face::Strong, 10.5, colour, heading);
    pager.y += 20.0;
    start
}

/// (ai) Ends a section with a bar down its left edge (when it stayed on one page).
fn close_box(pager: &mut Pager, (page, top): (usize, f32), colour: Colour) {
    pager.y += 6.0;
    if pager.pages.len() == page {
        let height = pager.y - top;
        pager.push(Op::Rect {
            x: LEFT,
            y: top,
            w: 3.0,
            h: height,
            colour,
        });
    }
    pager.y += 6.0;
}

/// (ai) The colour chips and full hash, with the OpenSSH-style randomart beside them: the same fingerprint the pages
/// in the app show, so a printed copy can be compared with a screen at a glance.
fn fingerprint(pager: &mut Pager, fingerprint: &FingerprintDto, left: f32) {
    let top = pager.y;
    // (ai) The colour chips and randomart are pictures of the hash, not words; the hash itself is read out.
    pager.start(Role::Decoration, "");
    let (w, h, gap) = (72.0, 15.0, 4.0);
    for (index, swatch) in fingerprint.swatches.iter().enumerate() {
        let x = left + (index % 4) as f32 * (w + gap);
        let y = top + (index / 4) as f32 * (h + gap);
        pager.push(Op::Rect {
            x,
            y,
            w,
            h,
            colour: hex(&swatch.color),
        });
        let size = 7.5;
        pager.push(Op::Text {
            x: x + (w - Face::Mono.width(&swatch.hex, size)) / 2.0,
            y: y + 10.5,
            face: Face::Mono,
            size,
            colour: if swatch.dark { (255, 255, 255) } else { INK },
            text: swatch.hex.clone(),
        });
    }
    let hash_y = top + 2.0 * (h + gap);
    pager.start(Role::Paragraph, &format!("sha256 {}", fingerprint.hash));
    pager.push(Op::Text {
        x: left,
        y: hash_y + 6.5,
        face: Face::Mono,
        size: 6.5,
        colour: MUTED,
        text: format!("sha256 {}", fingerprint.hash),
    });

    let (size, leading) = (5.8, 6.6);
    let art_left = left + 4.0 * (w + gap) + 8.0;
    pager.start(Role::Decoration, "");
    for (line, text) in fingerprint.randomart.lines().enumerate() {
        pager.push(Op::Text {
            x: art_left,
            y: top + size + line as f32 * leading,
            face: Face::Mono,
            size,
            colour: INK,
            text: text.to_string(),
        });
    }
    let art_height = fingerprint.randomart.lines().count() as f32 * leading;
    pager.y = (hash_y + 12.0).max(top + art_height + 4.0);
}

fn qr(pager: &mut Pager, link: &str, left: f32, top: f32, size: f32) {
    let Ok(code) = qrcode::QrCode::new(link.as_bytes()) else {
        return;
    };
    let width = code.width();
    let quiet = 2;
    let module = size / (width + quiet * 2) as f32;
    for (index, colour) in code.to_colors().into_iter().enumerate() {
        if colour == qrcode::Color::Dark {
            let (column, row) = (index % width, index / width);
            pager.push(Op::Rect {
                x: left + (column + quiet) as f32 * module,
                y: top + (row + quiet) as f32 * module,
                w: module + 0.05,
                h: module + 0.05,
                colour: INK,
            });
        }
    }
}

/// (ai) The size of the part labels and "CHANGED BY" notes; no signed text is set at this size, which is how the
/// checkers know to skip them (`check_pdf.py`'s PART_LABEL).
const PART_LABEL: f32 = 7.5;

/// (ai) A rule and a small label where a part of the agreement begins.
fn part_label(pager: &mut Pager, label: &str) {
    pager.room(30.0 + BODY * 2.0);
    pager.y += 8.0;
    let y = pager.y;
    pager.push(Op::Rect {
        x: LEFT,
        y,
        w: RIGHT - LEFT,
        h: 0.5,
        colour: RULE,
    });
    pager.y += 5.0;
    pager.start(Role::Heading(2), label);
    pager.text(LEFT, Face::Strong, PART_LABEL, MUTED, label);
    pager.y += PART_LABEL + 6.0;
}

fn section_text(pager: &mut Pager, section: &SectionDto) {
    let indent = LEFT + section.depth.saturating_sub(1) as f32 * 18.0;
    let mut line = Vec::new();
    let mut headed = None;
    match section.kind {
        BlockKind::Title => {
            pager.y += 4.0;
            pager.lead(Role::Heading(1), &section.text);
            pager.paragraph(words(&section.text, Face::Strong, INK), 14.0, LEFT, RIGHT);
            pager.y += 4.0;
            return;
        }
        BlockKind::Field => {
            line.extend(words(
                &format!("{}:", section.heading.as_deref().unwrap_or("")),
                Face::Strong,
                INK,
            ));
            if section.text.trim().is_empty() {
                line.extend(words("not filled in", Face::Text, AMBER));
            } else {
                line.extend(words(&section.text, Face::Text, INK));
            }
        }
        BlockKind::Change => {
            // (ai) The hashed text introduces the Changes with this sentence; print it, so every signed word shows.
            if section.label.as_deref() == Some("Change 1") {
                pager.paragraph(words(CHANGES_INTRO, Face::Text, INK), BODY, indent, RIGHT);
                pager.y += 5.0;
            }
            // (ai) A published Change since deleted: "Change 2. [Deleted]", as in the signed text.
            let Some(amends) = section.amends.as_ref() else {
                line.extend(words(
                    &format!("{}.", section.label.as_deref().unwrap_or("Change")),
                    Face::Strong,
                    INK,
                ));
                line.extend(words(&section.text, Face::Text, MUTED));
                pager.paragraph(line, BODY, indent, RIGHT);
                pager.y += 5.0;
                return;
            };
            let effect = match amends.effect {
                Effect::Replaces => "replaces",
                Effect::AddsTo => "adds to",
                Effect::Removes => "removes",
            };
            line.extend(words(section.label.as_deref().unwrap_or("Change"), Face::Strong, INK));
            line.extend(words(&format!("({effect} {}).", amends.reference), Face::Text, INK));
            line.extend(words(&section.text, Face::Text, INK));
        }
        BlockKind::Table => {
            let rows: Vec<Vec<Vec<Word>>> = table_rows(&section.text)
                .iter()
                .enumerate()
                .map(|(at, row)| {
                    let face = if at == 0 { Face::Strong } else { Face::Text };
                    row.iter().map(|cell| words(cell, face, INK)).collect()
                })
                .collect();
            pager.table(&rows, indent);
            return;
        }
        _ => {
            if let Some(label) = &section.label {
                line.extend(words(label, Face::Strong, INK));
            }
            if let Some(heading) = &section.heading {
                line.extend(words(&titled(heading), Face::Strong, INK));
                // (ai) A titled section's number and title are its heading: H3 at the top level, H4 below it, and so
                // on (the title is H1 and the parts H2).
                let level = (section.depth as u16 + 2).min(6);
                headed = Some((level, line.len()));
            }
            let text: String = section
                .spans
                .iter()
                .map(|span| match span {
                    ResolvedSpan::Text { text } => text.as_str(),
                    ResolvedSpan::Ref { label, .. } => label.as_str(),
                })
                .collect();
            line.extend(words(&text, Face::Text, INK));
        }
    }
    pager.headed_paragraph(line, headed, BODY, indent, RIGHT);
    pager.y += 5.0;
}

fn draw(surface: &mut Surface<'_>, op: &Op) {
    match op {
        Op::Text {
            x,
            y,
            face,
            size,
            colour,
            text,
        } => {
            surface.set_fill(Some(fill(*colour)));
            for (offset, typeface, run) in face.runs(text, *size) {
                surface.draw_text(
                    Point::from_xy(*x + offset, *y),
                    typeface.font.clone(),
                    *size,
                    &run,
                    false,
                    TextDirection::Auto,
                );
            }
        }
        Op::Rect { x, y, w, h, colour } => {
            let Some(rect) = Rect::from_xywh(*x, *y, *w, *h) else {
                return;
            };
            let mut builder = PathBuilder::new();
            builder.push_rect(rect);
            if let Some(path) = builder.finish() {
                surface.set_fill(Some(fill(*colour)));
                surface.draw_path(&path);
            }
        }
    }
}

fn fill((r, g, b): Colour) -> Fill {
    Fill {
        paint: rgb::Color::new(r, g, b).into(),
        ..Fill::default()
    }
}

/// (ai) "#a1b2c3" (or "a1b2c3") as a colour; ink if it isn't one.
fn hex(text: &str) -> Colour {
    let digits = text.trim_start_matches('#');
    let channel = |at: usize| {
        digits
            .get(at..at + 2)
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
    };
    match (channel(0), channel(2), channel(4)) {
        (Some(r), Some(g), Some(b)) => (r, g, b),
        _ => INK,
    }
}

fn metadata(printout: &PrintoutDto) -> Metadata {
    let hash = &printout.fingerprint.hash;
    Metadata::new()
        .title(format!("{}, version {}", printout.title, printout.version))
        .description(format!(
            "SHA-256 of the attached text \u{201c}{}\u{201d}: {hash}. Check it at {}",
            printout.text_name, printout.verify_url
        ))
        .keywords(
            [
                Some(format!("sha256:{hash}")),
                printout
                    .signed
                    .as_ref()
                    .and_then(|signed| signed.record_hash.as_ref())
                    .map(|record| format!("record-sha256:{record}")),
                printout
                    .signed
                    .as_ref()
                    .and_then(|signed| signed.seals.last())
                    .map(|last| format!("signed-sha256:{}", last.seal)),
                printout
                    .standard_check
                    .as_ref()
                    .and_then(|check| check.actual.as_ref())
                    .map(|standard| format!("standard-sha256:{standard}")),
                Some(format!("verify:{}", printout.verify_url)),
            ]
            .into_iter()
            .flatten()
            .collect(),
        )
        .creator(crate::config::product_name())
        .creation_date(date(printout.published_at))
        .language("en".to_string())
}

fn date(at: Timestamp) -> DateTime {
    let part = |pattern: &str| at.format(pattern).parse::<u16>().unwrap_or(0);
    DateTime::new(part("%Y"))
        .month(part("%m") as u8)
        .day(part("%d") as u8)
        .hour(part("%H") as u8)
        .minute(part("%M") as u8)
        .second(part("%S") as u8)
        .utc_offset_hour(0)
}

fn day(at: Timestamp) -> String {
    at.format("%B %-d, %Y")
}

fn when(at: Timestamp) -> String {
    at.format("%b %-d, %Y, %H:%M UTC")
}
