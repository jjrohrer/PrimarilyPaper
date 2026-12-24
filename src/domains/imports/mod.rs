//! (ai) Imports: an old contract uploaded as a Word file or PDF. The file is kept exactly as uploaded (the original,
//! fingerprinted on arrival) and converted into an agreement the team can edit; the agreement says which original it
//! came from until someone has checked the conversion against it.

pub mod convert;
mod models;
pub mod ops;
pub mod pages;
pub mod status;

use laravel::time::Timestamp;
use serde::Serialize;

/// (ai) What the agreement page says about the original it came from.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OriginalDto {
    pub file_name: String,
    pub format: String,
    pub size: i64,
    pub sha256: String,
    pub uploaded_by: Option<String>,
    pub uploaded_at: Timestamp,
    pub checked_by: Option<String>,
    pub checked_at: Option<Timestamp>,
}
