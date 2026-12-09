//! (ai) Emails about signing. Views are in `resources/views/mail/`; both share the app's mail frame.

use laravel::mail::{Attachment, Mailable};
use serde::Serialize;

/// (ai) To each signer: a link to read and sign one exact version.
#[derive(Mailable, Serialize)]
#[mail(subject = "{sender} asks you to sign {title}", view = "mail.signature-request")]
pub struct SignatureRequestEmail {
    pub sender: String,
    pub title: String,
    pub version: String,
    pub party: String,
    pub hash: String,
    pub url: String,
}

/// (ai) To the address a signing link used to go to, when the sender moves it to another: so a redirected signature
/// can't happen unnoticed.
#[derive(Mailable, Serialize)]
#[mail(subject = "Your signing link for {title} was moved", view = "mail.signer-moved")]
pub struct SignerMovedEmail {
    pub changed_by: String,
    pub title: String,
    pub version: String,
    pub party: String,
    pub new_email: String,
}

/// (ai) To a signer who hasn't signed yet: the same request again, with a fresh link that replaces the earlier one
/// (only a hash of each link is kept, so the old one can't be re-sent).
#[derive(Mailable, Serialize)]
#[mail(
    subject = "Reminder: {sender} asks you to sign {title}",
    view = "mail.signature-reminder"
)]
pub struct SignatureReminderEmail {
    pub sender: String,
    pub title: String,
    pub version: String,
    pub party: String,
    pub hash: String,
    pub url: String,
    /// (ai) When the request first went out, e.g. "Dec 1, 2026".
    pub sent_on: String,
}

/// (ai) To everyone, once all have signed: who signed when, with the signed text and the signature record attached,
/// so anyone can check the hash with `shasum -a 256` without trusting us.
#[derive(Mailable, Serialize)]
#[mail(subject = "Signed: {title}", view = "mail.signed-copy")]
pub struct SignedCopyEmail {
    pub title: String,
    pub version: String,
    pub hash: String,
    pub file_name: String,
    pub record_name: String,
    /// (ai) The signature record's own SHA-256, which the agreement's next record will name.
    pub record_hash: String,
    pub signatures: Vec<String>,
    #[serde(skip)]
    #[mail(attach)]
    pub text: Attachment,
    #[serde(skip)]
    #[mail(attach)]
    pub record: Attachment,
}
