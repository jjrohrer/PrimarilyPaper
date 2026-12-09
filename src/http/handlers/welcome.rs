use laravel::inertia::{self, Page, props};

use crate::domains::hashing;

/// (ai) A real clause, hashed live, so the landing page shows exactly what a visitor can check with `shasum`.
const SAMPLE_CLAUSE: &str = "Each party will keep the other party's Confidential Information confidential.";

pub async fn show() -> Page {
    let canonical = hashing::canonical(SAMPLE_CLAUSE);
    let fingerprint = hashing::fingerprint_of(&hashing::sha256(&canonical), &canonical);

    inertia::render("Welcome", props! { sample_clause => SAMPLE_CLAUSE, fingerprint })
}
