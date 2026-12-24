//! (ai) A PDF's text, page by page, with its bullets. `pdf_extract` alone gives the words only: many programs draw a
//! bullet as a shape or in a symbol font, so a list came out as one run-on paragraph. This reads where each line
//! starts as well: a bulleted line always starts "• " (or "◦ "), and a blank line follows a list.

use pdf_extract::{ColorSpace, Document, MediaBox, OutputDev, OutputError, Path, PathOp, Transform, output_doc_page};

use super::convert::ConvertError;

pub(super) fn pages(bytes: &[u8]) -> Result<Vec<String>, ConvertError> {
    let mut document = Document::load_mem(bytes).map_err(|_| ConvertError::Unreadable)?;
    if document.is_encrypted() {
        document.decrypt("").map_err(|_| ConvertError::Unreadable)?;
    }

    document
        .get_pages()
        .into_keys()
        .map(|number| {
            let mut page = Page::default();
            // (ai) A page that can't be read fails the file: a contract mustn't come in with pages quietly missing.
            output_doc_page(&document, &mut page, number).map_err(|_| ConvertError::Unreadable)?;
            Ok(page.text())
        })
        .collect()
}

/// (ai) A visible character: where it starts and ends across the page.
#[derive(Clone, Copy, Debug)]
struct Glyph {
    from: f64,
    to: f64,
}

#[derive(Debug, Default)]
struct Line {
    text: String,
    /// (ai) Set apart from the line above.
    spaced: bool,
    baseline: f64,
    size: f64,
    first: Option<Glyph>,
    second: Option<Glyph>,
}

/// (ai) A small shape, filled or outlined, which is a bullet when a line starts just to its right.
#[derive(Clone, Copy, Debug)]
struct Mark {
    sign: char,
    left: f64,
    right: f64,
    bottom: f64,
    top: f64,
}

#[derive(Default)]
struct Page {
    lines: Vec<Line>,
    marks: Vec<Mark>,
    word_starts: bool,
    last_end: f64,
    last_y: f64,
}

/// (ai) The list item a line may belong to: where its bullet and its text start.
struct Item {
    bullet: f64,
    text: f64,
    /// (ai) Later lines of the item line up under its text, not under the bullet.
    hanging: bool,
}

impl Page {
    fn shapes(&mut self, at: &Transform, path: &Path, sign: char) {
        // (ai) One path can hold several shapes, each starting with a move or a rectangle.
        let mut shapes: Vec<Vec<(f64, f64)>> = Vec::new();
        for op in &path.ops {
            match *op {
                PathOp::MoveTo(x, y) => shapes.push(vec![(x, y)]),
                PathOp::Rect(x, y, width, height) => shapes.push(vec![(x, y), (x + width, y + height)]),
                PathOp::LineTo(x, y) | PathOp::CurveTo(_, _, _, _, x, y) => {
                    if let Some(shape) = shapes.last_mut() {
                        shape.push((x, y));
                    }
                }
                PathOp::Close => {}
            }
        }
        for shape in shapes {
            let mut mark = Mark {
                sign,
                left: f64::MAX,
                right: f64::MIN,
                bottom: f64::MAX,
                top: f64::MIN,
            };
            for (x, y) in shape {
                let across = x * at.m11 + y * at.m21 + at.m31;
                let up = x * at.m12 + y * at.m22 + at.m32;
                mark.left = mark.left.min(across);
                mark.right = mark.right.max(across);
                mark.bottom = mark.bottom.min(up);
                mark.top = mark.top.max(up);
            }
            self.marks.push(mark);
        }
    }

    fn text(&self) -> String {
        let mut out = String::new();
        let mut item: Option<Item> = None;
        let mut before = "";
        for line in &self.lines {
            let start = line.first.map_or(0.0, |glyph| glyph.from);
            let bullet = self.bullet(line, item.as_ref(), before);
            if line.spaced {
                out.push('\n');
            }
            if let Some((sign, text, found)) = bullet {
                out.push(sign);
                out.push(' ');
                out.push_str(text);
                item = Some(found);
            } else {
                let after_list = item.as_ref().is_some_and(|item| {
                    start < item.text - line.size * 0.3
                        && (item.hanging || before.trim_end().ends_with(['.', ';', ':']))
                });
                if after_list {
                    item = None;
                    if !line.spaced {
                        out.push('\n');
                    }
                }
                out.push_str(&line.text);
            }
            out.push('\n');
            if !line.text.trim().is_empty() {
                before = &line.text;
            }
        }

        out
    }

    /// (ai) The line's bullet, if it has one: how it's written, the text after it, and the item it starts.
    fn bullet<'a>(&self, line: &'a Line, item: Option<&Item>, before: &str) -> Option<(char, &'a str, Item)> {
        let text = line.text.trim_start();
        let first = line.first?;
        let em = line.size;
        let sign = text.chars().next()?;
        let rest = text[sign.len_utf8()..].trim_start();
        if let Some(second) = line.second {
            let gap = second.from - first.to;
            let same_list = item.is_some_and(|item| (item.bullet - first.from).abs() < em * 0.3);
            let written = match sign {
                '•' | '‣' | '▪' | '■' | '●' | '·' | '∙' | '➢' | '✓' | '\u{F000}'..='\u{F0FF}' => {
                    Some('•')
                }
                '◦' | '○' => Some('◦'),
                // (ai) Word's second-level bullet is a letter o.
                'o' if gap > em * 0.2 => Some('◦'),
                // (ai) A wrapped sentence can start with a dash too.
                '-' | '–' | '—' | '*'
                    if gap > em * 0.8
                        || gap > em * 0.1 && (same_list || before.trim_end().ends_with([':', ';', '.'])) =>
                {
                    Some('•')
                }
                _ => None,
            };
            if let Some(written) = written {
                return Some((
                    written,
                    rest,
                    Item {
                        bullet: first.from,
                        text: second.from,
                        hanging: gap > em * 0.4,
                    },
                ));
            }
        }
        let mark = self.marks.iter().find(|mark| {
            let (width, height) = (mark.right - mark.left, mark.top - mark.bottom);
            let middle = (mark.top + mark.bottom) / 2.0 - line.baseline;
            (em * 0.12..em * 0.7).contains(&width)
                && (0.6..1.7).contains(&(width / height))
                && (em * 0.1..em * 3.0).contains(&(first.from - mark.right))
                && (0.0..em * 0.8).contains(&middle)
        })?;

        Some((
            mark.sign,
            text,
            Item {
                bullet: mark.left,
                text: first.from,
                hanging: true,
            },
        ))
    }
}

impl OutputDev for Page {
    fn begin_page(
        &mut self,
        _page: u32,
        _media_box: &MediaBox,
        _art_box: Option<(f64, f64, f64, f64)>,
    ) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_page(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    /// (ai) Lines and spaces are told apart as `pdf_extract::PlainTextOutput` does.
    fn output_character(
        &mut self,
        at: &Transform,
        width: f64,
        _spacing: f64,
        font_size: f64,
        text: &str,
    ) -> Result<(), OutputError> {
        let size = (font_size * (at.m11 + at.m21) * font_size * (at.m12 + at.m22))
            .abs()
            .sqrt();
        let (x, y) = (at.m31, at.m32);
        let moved = (y - self.last_y).abs();
        let spaced = self.word_starts && moved > size * 1.5;
        let wrapped = self.word_starts && x < self.last_end && moved > size * 0.5;
        if self.lines.is_empty() || spaced || wrapped {
            self.lines.push(Line {
                spaced: spaced && wrapped,
                baseline: y,
                size,
                ..Line::default()
            });
        } else if self.word_starts && x > self.last_end + size * 0.1 {
            self.lines.last_mut().unwrap().text.push(' ');
        }
        let line = self.lines.last_mut().unwrap();
        line.text.push_str(text);
        let end = x + width * size;
        if text.is_empty() && width > 0.0 {
            // (ai) A character the file gives no letter for: a bullet in a symbol font, when it starts a line.
            self.marks.push(Mark {
                sign: '•',
                left: x,
                right: end,
                bottom: y + size * 0.1,
                top: y + size * 0.1 + (end - x),
            });
        }
        if !text.trim().is_empty() {
            let glyph = Glyph { from: x, to: end };
            if line.first.is_none() {
                line.first = Some(glyph);
            } else if line.second.is_none() {
                line.second = Some(glyph);
            }
        }
        self.word_starts = false;
        self.last_y = y;
        self.last_end = end;
        Ok(())
    }

    fn begin_word(&mut self) -> Result<(), OutputError> {
        self.word_starts = true;
        Ok(())
    }

    fn end_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_line(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn fill(&mut self, at: &Transform, _: &ColorSpace, _: &[f64], path: &Path) -> Result<(), OutputError> {
        self.shapes(at, path, '•');
        Ok(())
    }

    fn stroke(&mut self, at: &Transform, _: &ColorSpace, _: &[f64], path: &Path) -> Result<(), OutputError> {
        self.shapes(at, path, '◦');
        Ok(())
    }
}
