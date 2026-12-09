//! (ai) Hashing: the one place that decides what bytes are hashed and how a hash is shown to people.
//! Anyone holding the canonical text can recompute the hash with `shasum -a 256`, and the fingerprint
//! (colour strip plus OpenSSH-style randomart) lets a person spot a mismatch without reading 64 characters.

use serde::Serialize;
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FingerprintDto {
    pub hash: String,
    pub swatches: Vec<SwatchDto>,
    pub randomart: String,
    /// (ai) The canonical text this hash should come from, sent only where the viewer may read it anyway, so their
    /// browser can recompute the hash itself (the verified badge) instead of taking ours on trust.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SwatchDto {
    pub hex: String,
    pub color: String,
    pub dark: bool,
}

/// (ai) UTF-8 in Unicode NFC, LF line endings, no trailing spaces, exactly one final newline.
pub fn canonical(text: &str) -> String {
    let normalized: String = text.replace("\r\n", "\n").replace('\r', "\n").nfc().collect();
    let lines: Vec<&str> = normalized.lines().map(str::trim_end).collect();

    format!("{}\n", lines.join("\n").trim_end_matches('\n'))
}

pub fn sha256(canonical_text: &str) -> String {
    hex::encode(Sha256::digest(canonical_text.as_bytes()))
}

/// (ai) SHA-256 of raw bytes (a PDF file), as lowercase hex.
pub fn sha256_bytes(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// (ai) A QR code for a link, as an SVG, for printouts: scanning it opens the page that checks the printed hash.
pub fn qr_svg(link: &str) -> String {
    match qrcode::QrCode::new(link.as_bytes()) {
        Ok(code) => code
            .render::<qrcode::render::svg::Color<'_>>()
            .min_dimensions(160, 160)
            .quiet_zone(true)
            .build(),
        Err(_) => String::new(),
    }
}

pub fn fingerprint(hash: &str) -> FingerprintDto {
    FingerprintDto {
        hash: hash.to_string(),
        swatches: swatches(hash),
        randomart: randomart(hash, "CONTRACT"),
        text: None,
    }
}

/// (ai) A fingerprint that carries the text it was recorded for, so the page can check the two agree.
pub fn fingerprint_of(hash: &str, canonical_text: &str) -> FingerprintDto {
    FingerprintDto {
        text: Some(canonical_text.to_string()),
        ..fingerprint(hash)
    }
}

/// (ai) Eight groups of eight hex characters; each group's colour is its own first six characters.
fn swatches(hash: &str) -> Vec<SwatchDto> {
    hash.as_bytes()
        .chunks(8)
        .filter_map(|chunk| std::str::from_utf8(chunk).ok())
        .filter(|group| group.len() >= 6)
        .map(|group| {
            let channel = |at: usize| u32::from_str_radix(&group[at..at + 2], 16).unwrap_or(0);
            let luminance = (channel(0) * 299 + channel(2) * 587 + channel(4) * 114) / 1000;

            SwatchDto {
                hex: group.to_string(),
                color: format!("#{}", &group[..6]),
                dark: luminance < 140,
            }
        })
        .collect()
}

/// (ai) OpenSSH's "drunken bishop" (sshkey.c `fingerprint_randomart`), byte for byte, so the stamp matches
/// what `ssh-keygen -lv` would draw for the same digest.
pub fn randomart(hash: &str, title: &str) -> String {
    const WIDTH: usize = 17;
    const HEIGHT: usize = 9;
    const SYMBOLS: &[u8] = b" .o+=*BOX@%&#/^SE";

    let bytes = hex::decode(hash).unwrap_or_default();
    let top = SYMBOLS.len() - 1;
    let mut field = [[0usize; HEIGHT]; WIDTH];
    let (mut x, mut y) = (WIDTH / 2, HEIGHT / 2);

    for byte in bytes {
        let mut bits = byte;
        for _ in 0..4 {
            x = if bits & 1 == 1 {
                (x + 1).min(WIDTH - 1)
            } else {
                x.saturating_sub(1)
            };
            y = if bits & 2 == 2 {
                (y + 1).min(HEIGHT - 1)
            } else {
                y.saturating_sub(1)
            };
            if field[x][y] < top - 2 {
                field[x][y] += 1;
            }
            bits >>= 2;
        }
    }

    field[WIDTH / 2][HEIGHT / 2] = top - 1;
    field[x][y] = top;

    let mut art = format!("+{:-^WIDTH$}+\n", format!("[{title}]"));
    for row in 0..HEIGHT {
        let line: String = (0..WIDTH)
            .map(|column| SYMBOLS[field[column][row].min(top)] as char)
            .collect();
        art.push_str(&format!("|{line}|\n"));
    }
    art.push_str(&format!("+{:-^WIDTH$}+", "[SHA256]"));

    art
}
