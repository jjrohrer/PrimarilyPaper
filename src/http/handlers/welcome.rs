use laravel::inertia::{self, Page, props};

use crate::domains::hashing;

/// (ai) A real clause, hashed live, so the landing page shows exactly what a visitor can check with `shasum`.
const SAMPLE_CLAUSE: &str = "Each party will keep the other party's Confidential Information confidential.";
/// (ai) The same clause with one letter dropped, to show that any change gives a completely different fingerprint.
const ALTERED_CLAUSE: &str = "Each party will keep the other party's Confidential Information confidental.";

pub async fn show() -> Page {
    let fingerprint = fingerprint_for(SAMPLE_CLAUSE);
    let altered_fingerprint = fingerprint_for(ALTERED_CLAUSE);

    inertia::render(
        "Welcome",
        props! {
            sample_clause => SAMPLE_CLAUSE,
            fingerprint,
            altered_clause => ALTERED_CLAUSE,
            altered_fingerprint,
        },
    )
}

fn fingerprint_for(text: &str) -> hashing::FingerprintDto {
    let canonical = hashing::canonical(text);
    hashing::fingerprint_of(&hashing::sha256(&canonical), &canonical)
}
