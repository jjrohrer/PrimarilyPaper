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

/// (ai) To the other side, when the sender says what they decided: which proposals were accepted, which weren't,
/// which are still open, a note, and a fresh link (to a newer published version, when there is one).
#[derive(Mailable, Serialize)]
#[mail(subject = "{sender} answered your review of {title}", view = "mail.review-update")]
pub struct ReviewUpdateEmail {
    pub sender: String,
    pub title: String,
    pub version: String,
    /// (ai) Whether the link now shows a newer version than the one they reviewed.
    pub newer: bool,
    pub hash: String,
    pub accepted: Vec<String>,
    pub declined: Vec<String>,
    pub open: Vec<String>,
    pub note: Option<String>,
    pub url: String,
}
