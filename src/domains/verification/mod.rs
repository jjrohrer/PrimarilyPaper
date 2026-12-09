//! (ai) Verification: copies anyone can check. A printout of a published version carries its title, version,
//! SHA-256 fingerprint and a QR code to the public verify page (`/verify/{hash}`), which says which published version
//! that hash is and whether it was signed, and checks a copy of the text in the reader's own browser. The text itself
//! downloads as the exact canonical `.txt` that `shasum -a 256` turns into the printed hash. The verify page never
//! returns an agreement's text: only someone who already holds the text (or its hash) learns anything. Every printout
//! also downloads as a PDF made on the server (`pdf.rs`) with the exact text attached inside and the fingerprint in its
//! metadata, which `check_pdf.py` (served at `/verify/check_pdf.py`) checks on the reader's own computer.

mod models;
pub mod ops;
pub mod pages;
pub mod pdf;
pub mod printout_pages;
pub mod status;

use laravel::str::Uuid;

/// (ai) Where the open-source PDF checker's source lives, for anyone who'd rather read it there than trust our copy.
pub const CHECKER_SOURCE: &str = "https://github.com/jjrohrer/PrimarilyPaper/blob/main/resources/checker/check_pdf.py";
use laravel::time::Timestamp;
use serde::Serialize;

use crate::domains::documents::blocks::SectionDto;
use crate::domains::hashing::FingerprintDto;
use crate::domains::signing::{CompletedDto, SealDto, SignerDto};
use crate::domains::templates::StandardCheckDto;

/// (ai) A PDF file the app issued, found by the SHA-256 of its bytes: which version, and whether it is a signed copy.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssuedPdfDto {
    pub issued: bool,
    pub version: Option<String>,
    pub content_hash: Option<String>,
    pub signed: bool,
    pub record_number: Option<i32>,
    pub issued_at: Option<Timestamp>,
}

/// (ai) One published version a hash belongs to, and its completed signatures.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MatchDto {
    /// (ai) Shown only to the agreement's team and the people asked to sign it: a title can name a person or a deal,
    /// and anyone who can guess the wording can compute the fingerprint. Everyone else sees None.
    pub title: Option<String>,
    pub version: String,
    pub published_at: Option<Timestamp>,
    pub signatures: Vec<CompletedDto>,
}

/// (ai) The public verify page for one hash.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VerifyDto {
    pub hash: String,
    /// (ai) Whether `hash` looks like a SHA-256 at all (64 hex characters).
    pub well_formed: bool,
    pub fingerprint: Option<FingerprintDto>,
    pub matches: Vec<MatchDto>,
}

/// (ai) A published version laid out for printing (or saving as PDF), with everything needed to check it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PrintoutDto {
    pub document_id: Uuid,
    pub title: String,
    pub version: String,
    pub published_at: Timestamp,
    pub sections: Vec<SectionDto>,
    pub fingerprint: FingerprintDto,
    pub verify_url: String,
    /// (ai) An SVG of the QR code for `verify_url`.
    pub qr: String,
    pub text_url: String,
    pub text_name: String,
    pub signatures: Vec<CompletedDto>,
    /// (ai) Where the toolbar's back link goes, and what it says.
    pub back_url: String,
    pub back_label: String,
    /// (ai) On a signed copy's printout: the signature block and the signature record.
    pub signed: Option<SignedPrintDto>,
    /// (ai) Where the same printout downloads as a PDF made on the server.
    pub pdf_url: String,
    /// (ai) The exact text that was hashed, attached inside the PDF.
    #[serde(skip)]
    pub canonical_text: String,
    /// (ai) Whether its Standard Terms are word for word the published standard it names.
    pub standard_check: Option<StandardCheckDto>,
}

/// (ai) A signed copy's signatures, printed after the text (never inside it: the text is what was hashed).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignedPrintDto {
    pub signers: Vec<SignerDto>,
    pub completed_at: Timestamp,
    pub record_number: Option<i32>,
    pub record_hash: Option<String>,
    /// (ai) The seal chain, in the order people signed; the last seal is the signed fingerprint.
    pub seals: Vec<SealDto>,
    /// (ai) The signature record as (file name, contents), attached inside the PDF beside the text.
    #[serde(skip)]
    pub record_file: Option<(String, String)>,
}
