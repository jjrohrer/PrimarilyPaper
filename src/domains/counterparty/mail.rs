//! (ai) Emails about counterparty review. Views are in `resources/views/mail/`; they share the app's mail frame.

use laravel::mail::Mailable;
use serde::Serialize;

/// (ai) To the other side: a link to read one exact version and propose changes, with the sender's note.
#[derive(Mailable, Serialize)]
#[mail(subject = "{sender} asks you to review {title}", view = "mail.review-invitation")]
pub struct ReviewInvitationEmail {
    pub sender: String,
    pub title: String,
    pub version: String,
    pub hash: String,
    pub message: Option<String>,
    pub url: String,
}
