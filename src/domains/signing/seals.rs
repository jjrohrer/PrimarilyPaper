//! (ai) A signed copy's seal chain: a way to show, with nothing but SHA-256 and what's printed, that these people
//! signed this exact text in this order. It is not a cryptographic signature (anyone who knows the inputs can compute
//! it); what makes it count is the public verify page listing the same signed fingerprint.
//!
//! - A signer key is `sha256(email)`, lowercased: the same for that person on every agreement.
//! - Seals go in the order people signed. The first is `sha256("{text fingerprint}\n{key}\n{time}\n")`, and each
//!   next one folds the seal before it in place of the text fingerprint. Times are UTC, `2027-01-06T14:02:00Z`.
//! - The last seal is the signed fingerprint.
//!
//! So each step is `printf '%s\n%s\n%s\n' PREVIOUS KEY TIME | shasum -a 256`.

use laravel::time::{Dates, Timestamp};

use super::SealDto;
use super::models::Signer;
use crate::domains::hashing;

/// (ai) The chain for a text fingerprint and its signers as (email, time signed). Signers are taken in the order
/// given; callers pass them in the order they signed.
pub fn chain(text_fingerprint: &str, signers: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut previous = text_fingerprint.to_string();
    signers
        .iter()
        .map(|(email, at)| {
            let key = hashing::sha256(&email.trim().to_lowercase());
            previous = hashing::sha256(&format!("{previous}\n{key}\n{at}\n"));
            (key, previous.clone())
        })
        .collect()
}

pub fn iso(at: Timestamp) -> String {
    at.format("%Y-%m-%dT%H:%M:%SZ")
}

/// (ai) The seals of a request's signers who have signed, in the order they signed (ties by their place on the
/// request).
pub(super) fn of(text_fingerprint: &str, signers: &[Signer]) -> Vec<SealDto> {
    let mut signed: Vec<&Signer> = signers.iter().filter(|signer| signer.signed_at.is_some()).collect();
    signed.sort_by_key(|signer| (signer.signed_at.map(iso), signer.position));
    let inputs: Vec<(String, String)> = signed
        .iter()
        .map(|signer| (signer.email.clone(), signer.signed_at.map(iso).unwrap_or_default()))
        .collect();
    let borrowed: Vec<(&str, &str)> = inputs.iter().map(|(email, at)| (email.as_str(), at.as_str())).collect();
    chain(text_fingerprint, &borrowed)
        .into_iter()
        .zip(signed)
        .zip(inputs.iter())
        .map(|(((key, seal), signer), (_, at))| SealDto {
            signer_id: signer.id,
            name: signer.name.clone(),
            key,
            signed_at: at.clone(),
            seal,
        })
        .collect()
}
