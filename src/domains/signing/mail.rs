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
    pub signatures: Vec<String>,
    #[serde(skip)]
    #[mail(attach)]
    pub text: Attachment,
    #[serde(skip)]
    #[mail(attach)]
    pub record: Attachment,
}
