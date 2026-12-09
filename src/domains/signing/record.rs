//! (ai) The two files a signed agreement is kept as. The signed text is exactly the canonical text that was hashed,
//! so `shasum -a 256` on it prints the hash everyone signed. The signature record says who signed it, for whom and
//! when; it sits beside the text rather than inside it, because adding signatures to the text would change its hash.
//!
//! Records form a signing log per agreement: each one names the SHA-256 of the record before it. Everyone who signed
//! keeps a copy of their record, so dropping or rewriting an earlier record breaks a link someone can check.

use laravel::time::{Dates, Timestamp};

use super::models::{SignatureRequest, Signer};

pub(super) fn text_name(request: &SignatureRequest) -> String {
    format!("{} v{}.txt", safe(&request.title), request.version)
}

pub(super) fn record_name(request: &SignatureRequest) -> String {
    format!("{} v{} signatures.txt", safe(&request.title), request.version)
}

/// (ai) One line per signer for the completion email: "Alex Kim for Party 2 (Globex), 2026-12-04 16:40:03 UTC".
pub(super) fn summary_line(signer: &Signer) -> String {
    format!(
        "{} for {}, {}",
        signer.signed_name.as_deref().unwrap_or(&signer.name),
        side(signer),
        signer.signed_at.map(utc).unwrap_or_else(|| "not signed".to_string()),
    )
}

pub(super) fn record(request: &SignatureRequest, sender: &str, signers: &[Signer]) -> String {
    let mut out = String::new();
    out.push_str("SIGNATURE RECORD\n\n");
    out.push_str(&format!(
        "This record lists who signed, for whom and when. It is not part of the signed text: that is the file\n\
         \"{}\", and running `shasum -a 256` on it prints the SHA-256 below.\n\n",
        text_name(request)
    ));
    out.push_str(&format!(
        "By signing, each person below agreed to enter into this agreement, version {}, as of its Effective Date.\n\n",
        request.version
    ));
    out.push_str(&format!("Agreement:  {}\n", request.title));
    out.push_str(&format!("Version:    {}\n", request.version));
    out.push_str(&format!("SHA-256:    {}\n", request.content_hash));
    out.push_str(&format!("Sent by:    {sender}, {}\n", utc(request.created_at)));
    if let Some(at) = request.completed_at {
        out.push_str(&format!("Completed:  {}\n", utc(at)));
    }
    if let Some(number) = request.record_number {
        out.push_str(&format!("Record:     {number} in this agreement's signing log\n"));
        out.push_str(&format!(
            "Previous:   {}\n",
            request
                .previous_record_hash
                .as_deref()
                .unwrap_or("none; this is the first record")
        ));
    }

    for (index, signer) in signers.iter().enumerate() {
        out.push_str(&format!("\n{}. {}, for {}\n", index + 1, signer.name, side(signer)));
        if let Some(title) = &signer.title {
            out.push_str(&format!("   Title:       {title}\n"));
        }
        if let Some(address) = &signer.notice_address {
            out.push_str(&format!(
                "   Notices to:  {}\n",
                address.split_whitespace().collect::<Vec<_>>().join(" ")
            ));
        }
        match (&signer.signed_at, &signer.signed_name) {
            (Some(at), Some(typed)) => {
                out.push_str(&format!(
                    "   Signature:   /{typed}/ (typed, with consent to sign electronically)\n"
                ));
                out.push_str(&format!("   Signed at:   {}\n", utc(*at)));
            }
            _ => out.push_str("   Not signed.\n"),
        }
        out.push_str(&format!("   Email:       {}\n", signer.email));
        if let Some(ip) = &signer.signed_ip {
            out.push_str(&format!("   IP address:  {ip}\n"));
        }
    }

    out
}

fn side(signer: &Signer) -> String {
    match &signer.organization {
        Some(organization) => format!("{} ({organization})", signer.party),
        None => signer.party.clone(),
    }
}

fn utc(at: Timestamp) -> String {
    at.format("%Y-%m-%d %H:%M:%S UTC")
}

fn safe(title: &str) -> String {
    title.replace(['/', '\\', ':', '"'], "-")
}
