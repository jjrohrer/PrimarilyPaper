//! (ai) A printout as a PDF made on the server: the same text, fingerprint, QR code, signatures and checking steps as
//! the printout page, with the exact canonical text attached inside the PDF (the file whose `shasum -a 256` is the
//! fingerprint) and the fingerprint written into its metadata (`sha256:…` and `verify:…` keywords), so the PDF can
//! be checked on its own: by hand, or with `check_pdf.py` (served at `/verify/check_pdf.py`).

use std::sync::LazyLock;

use krilla::color::rgb;
use krilla::embed::{AssociationKind, EmbeddedFile, MimeType};
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::{DateTime, Metadata};
use krilla::page::PageSettings;
use krilla::paint::Fill;
use krilla::surface::Surface;
use krilla::text::{Font, TextDirection};
use krilla::{Data, Document};
use laravel::time::{Dates, Timestamp};

use super::PrintoutDto;
use crate::domains::documents::blocks::{BlockKind, Effect, ResolvedSpan, SectionDto};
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
struct Word {
    face: Face,
    colour: Colour,
    text: String,
}

/// (ai) Lays content out top to bottom, starting a new page whenever the next thing wouldn't fit.
struct Pager {
    pages: Vec<Vec<Op>>,
    y: f32,
}

impl Pager {
    fn new() -> Self {
        Self {
            pages: vec![Vec::new()],
            y: TOP,
        }
    }

    fn ops(&mut self) -> &mut Vec<Op> {
        self.pages.last_mut().expect("(ai) there is always a page")
    }

    fn room(&mut self, height: f32) {
        if self.y + height > BOTTOM {
            self.pages.push(Vec::new());
            self.y = TOP;
        }
    }

    fn text(&mut self, x: f32, face: Face, size: f32, colour: Colour, text: &str) {
        let y = self.y + size;
        self.ops().push(Op::Text {
            x,
            y,
            face,
            size,
            colour,
            text: text.to_string(),
        });
    }

    fn rule(&mut self, gap: f32) {
        self.room(gap * 2.0);
        self.y += gap;
        let y = self.y;
        self.ops().push(Op::Rect {
            x: LEFT,
            y,
            w: RIGHT - LEFT,
            h: 0.6,
            colour: RULE,
        });
        self.y += gap;
    }

    /// (ai) Wraps words to the width between `left` and `right`; `size` sets the type and the line height.
    fn paragraph(&mut self, words: Vec<Word>, size: f32, left: f32, right: f32) {
        let space = Face::Text.width(" ", size);
        let leading = size * 1.45;
        let mut line: Vec<(f32, &Word)> = Vec::new();
        let mut x = left;
        let mut lines: Vec<Vec<(f32, &Word)>> = Vec::new();
        for word in &words {
            let width = word.face.width(&word.text, size);
            if !line.is_empty() && x + width > right {
                lines.push(std::mem::take(&mut line));
                x = left;
            }
            line.push((x, word));
            x += width + space;
        }
        if !line.is_empty() {
            lines.push(line);
        }
        // (ai) A short paragraph (a signature record, a checking step) stays on one page.
        if lines.len() <= 3 {
            self.room(leading * lines.len() as f32);
        }
        for line in lines {
            self.room(leading);
            for (x, word) in line {
                self.text(x, word.face, size, word.colour, &word.text);
            }
            self.y += leading;
        }
    }
}

fn words(text: &str, face: Face, colour: Colour) -> Vec<Word> {
    text.split_whitespace()
        .flat_map(|word| split_long(word, face))
        .map(|text| Word { face, colour, text })
        .collect()
}

/// (ai) A "word" too wide for a line (a hash, a long URL) is cut into pieces that fit.
fn split_long(word: &str, face: Face) -> Vec<String> {
    let mut pieces = vec![String::new()];
    for c in word.chars() {
        let current = pieces.last_mut().expect("(ai) never empty");
        if face.width(current, BODY) + face.width(&c.to_string(), BODY) > RIGHT - LEFT - 40.0 {
            pieces.push(String::new());
        }
        pieces.last_mut().expect("(ai) never empty").push(c);
    }
    pieces
}

/// (ai) The PDF bytes for a printout.
pub fn render(printout: &PrintoutDto) -> laravel::Result<Vec<u8>> {
    let mut pager = Pager::new();
    header(&mut pager, printout);
    for section in &printout.sections {
        section_text(&mut pager, section);
    }
    if let Some(signed) = &printout.signed {
        pager.rule(12.0);
        pager.room(40.0);
        pager.room(130.0);
        pager.text(LEFT, Face::Strong, 12.0, INK, "Signatures");
        pager.y += 18.0;
        pager.paragraph(
            words(
                "On the text with this fingerprint, the same as at the foot of every page:",
                Face::Text,
                MUTED,
            ),
            8.5,
            LEFT,
            RIGHT,
        );
        pager.y += 2.0;
        fingerprint(&mut pager, &printout.fingerprint);
        pager.y += 14.0;
        for signer in &signed.signers {
            pager.room(84.0);
            let party = match &signer.organization {
                Some(organization) => format!("{}: {organization}", signer.party),
                None => signer.party.clone(),
            };
            pager.text(LEFT, Face::Strong, 9.5, INK, &party);
            pager.y += 16.0;
            pager.text(
                LEFT + 8.0,
                Face::Signature,
                21.0,
                INK,
                signer.signed_name.as_deref().unwrap_or(""),
            );
            pager.y += 27.0;
            let y = pager.y;
            pager.ops().push(Op::Rect {
                x: LEFT,
                y,
                w: 240.0,
                h: 0.6,
                colour: INK,
            });
            pager.y += 5.0;
            let mut details = vec![signer.name.clone()];
            if let Some(email) = &signer.email {
                details.push(email.clone());
            }
            if let Some(at) = signer.signed_at {
                details.push(format!("signed {}", when(at)));
            }
            pager.paragraph(words(&details.join(" · "), Face::Text, MUTED), 8.5, LEFT, RIGHT);
            pager.y += 10.0;
        }
        let record = match (&signed.record_number, &signed.record_hash) {
            (Some(number), Some(hash)) => format!(
                "Signed by everyone {}. The signature record is record {number} in this agreement's signing log; its SHA-256 is {hash}.",
                when(signed.completed_at)
            ),
            _ => format!("Signed by everyone {}.", when(signed.completed_at)),
        };
        pager.paragraph(words(&record, Face::Text, MUTED), 8.5, LEFT, RIGHT);
    }
    how_to_check(&mut pager, printout);

    let mut document = Document::new();
    document.set_metadata(metadata(printout));
    let total = pager.pages.len();
    for (index, ops) in pager.pages.into_iter().enumerate() {
        let mut page = document.start_page_with(
            PageSettings::from_wh(WIDTH, HEIGHT).ok_or_else(|| laravel::Error::msg("(ai) a page size"))?,
        );
        let mut surface = page.surface();
        for op in &ops {
            draw(&mut surface, op);
        }
        let footer = format!(
            "{} · version {} · sha256 {} · page {} of {total}",
            printout.title,
            printout.version,
            printout.fingerprint.hash,
            index + 1
        );
        let size = 6.5;
        let x = (WIDTH - Face::Mono.width(&footer, size)) / 2.0;
        draw(
            &mut surface,
            &Op::Text {
                x: x.max(24.0),
                y: HEIGHT - 36.0,
                face: Face::Mono,
                size,
                colour: MUTED,
                text: footer,
            },
        );
        surface.finish();
        page.finish();
    }
    document.embed_file(EmbeddedFile {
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
    });

    document
        .finish()
        .map_err(|error| laravel::Error::msg(format!("(ai) the PDF couldn't be written: {error:?}")))
}

fn header(pager: &mut Pager, printout: &PrintoutDto) {
    let qr_size = 84.0;
    let qr_left = RIGHT - qr_size;
    pager.text(
        LEFT,
        Face::Text,
        8.5,
        MUTED,
        &format!(
            "Version {} · published {}",
            printout.version,
            when(printout.published_at)
        ),
    );
    pager.y += 16.0;
    pager.paragraph(words(&printout.title, Face::Strong, INK), 18.0, LEFT, qr_left - 16.0);
    pager.y += 4.0;
    fingerprint(pager, &printout.fingerprint);
    qr(pager, &printout.verify_url, qr_left, TOP, qr_size);
    pager.ops().push(Op::Text {
        x: qr_left + (qr_size - Face::Text.width("Scan to check", 6.5)) / 2.0,
        y: TOP + qr_size + 9.0,
        face: Face::Text,
        size: 6.5,
        colour: MUTED,
        text: "Scan to check".to_string(),
    });
    pager.y = pager.y.max(TOP + qr_size + 14.0);
    pager.rule(10.0);
}

/// (ai) The colour chips and full hash, with the OpenSSH-style randomart beside them: the same fingerprint the pages
/// in the app show, so a printed copy can be compared with a screen at a glance.
fn fingerprint(pager: &mut Pager, fingerprint: &FingerprintDto) {
    let top = pager.y;
    let (w, h, gap) = (72.0, 15.0, 4.0);
    for (index, swatch) in fingerprint.swatches.iter().enumerate() {
        let x = LEFT + (index % 4) as f32 * (w + gap);
        let y = top + (index / 4) as f32 * (h + gap);
        pager.ops().push(Op::Rect {
            x,
            y,
            w,
            h,
            colour: hex(&swatch.color),
        });
        let size = 7.5;
        pager.ops().push(Op::Text {
            x: x + (w - Face::Mono.width(&swatch.hex, size)) / 2.0,
            y: y + 10.5,
            face: Face::Mono,
            size,
            colour: if swatch.dark { (255, 255, 255) } else { INK },
            text: swatch.hex.clone(),
        });
    }
    let hash_y = top + 2.0 * (h + gap);
    pager.ops().push(Op::Text {
        x: LEFT,
        y: hash_y + 6.5,
        face: Face::Mono,
        size: 6.5,
        colour: MUTED,
        text: format!("sha256 {}", fingerprint.hash),
    });

    let (size, leading) = (5.8, 6.6);
    let art_left = LEFT + 4.0 * (w + gap) + 8.0;
    for (line, text) in fingerprint.randomart.lines().enumerate() {
        pager.ops().push(Op::Text {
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
            pager.ops().push(Op::Rect {
                x: left + (column + quiet) as f32 * module,
                y: top + (row + quiet) as f32 * module,
                w: module + 0.05,
                h: module + 0.05,
                colour: INK,
            });
        }
    }
}

fn section_text(pager: &mut Pager, section: &SectionDto) {
    let indent = LEFT + section.depth.saturating_sub(1) as f32 * 18.0;
    let mut line = Vec::new();
    match section.kind {
        BlockKind::Title => {
            pager.y += 4.0;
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
        BlockKind::Change if section.amends.is_some() => {
            let amends = section.amends.as_ref().expect("(ai) checked above");
            let effect = match amends.effect {
                Effect::Replaces => "replaces",
                Effect::AddsTo => "adds to",
                Effect::Removes => "removes",
            };
            line.extend(words(section.label.as_deref().unwrap_or("Change"), Face::Strong, INK));
            line.extend(words(&format!("({effect} {}).", amends.reference), Face::Text, INK));
            line.extend(words(&section.text, Face::Text, INK));
        }
        _ => {
            if let Some(label) = &section.label {
                line.extend(words(label, Face::Strong, INK));
            }
            if let Some(heading) = &section.heading {
                line.extend(words(&format!("{heading}."), Face::Strong, INK));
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
    pager.paragraph(line, BODY, indent, RIGHT);
    pager.y += 5.0;
}

fn how_to_check(pager: &mut Pager, printout: &PrintoutDto) {
    pager.rule(12.0);
    pager.room(120.0);
    pager.text(LEFT, Face::Strong, 10.0, INK, "How to check this copy");
    pager.y += 18.0;
    let hash = &printout.fingerprint.hash;
    let steps = [
        format!(
            "The exact text is attached to this PDF as \u{201c}{}\u{201d}. Save it from your PDF reader's attachments panel and run shasum -a 256 on it: it must print {hash}, the fingerprint on every page.",
            printout.text_name
        ),
        format!(
            "Scan the code or visit {}. It names the published version with this fingerprint, and whether it was signed.",
            printout.verify_url
        ),
        format!(
            "Or let check_pdf.py do both: it takes the attached text out of this PDF, hashes it and compares it with the fingerprint written into the PDF. It's a short open-source script with no dependencies: {}.",
            printout
                .verify_url
                .rsplit_once("/verify/")
                .map_or(String::new(), |(base, _)| format!("{base}/verify/check_pdf.py"))
        ),
    ];
    for (index, step) in steps.iter().enumerate() {
        let number = format!("{}.", index + 1);
        pager.room(12.0);
        pager.text(LEFT, Face::Text, 8.5, INK, &number);
        pager.paragraph(words(step, Face::Text, INK), 8.5, LEFT + 14.0, RIGHT);
        pager.y += 3.0;
    }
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
        .keywords(vec![
            format!("sha256:{hash}"),
            format!("verify:{}", printout.verify_url),
        ])
        .creator(laravel::config().app.name.clone())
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

fn when(at: Timestamp) -> String {
    at.format("%b %-d, %Y, %H:%M UTC")
}
