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

/// (ai) To the sender's own advisor: the agreement to advise on, opened from their account rather than a link.
#[derive(Mailable, Serialize)]
#[mail(
    subject = "{sender} asks for your advice on {title}",
    view = "mail.advisor-invitation"
)]
pub struct AdvisorInvitationEmail {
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
    /// (ai) The sender's advisor: no "ready to sign", and the link opens their account.
    pub advisor: bool,
    pub url: String,
}

/// (ai) To the other side when they haven't answered yet: their link again (a new one, replacing the old).
#[derive(Mailable, Serialize)]
#[mail(subject = "A reminder to review {title}", view = "mail.review-reminder")]
pub struct ReviewReminderEmail {
    pub sender: String,
    pub title: String,
    pub version: String,
    pub hash: String,
    pub advisor: bool,
    pub url: String,
    pub sent_on: String,
}

/// (ai) To the other side when the sender withdraws the invitation: their link no longer opens the agreement.
#[derive(Mailable, Serialize)]
#[mail(
    subject = "{sender} withdrew the request to review {title}",
    view = "mail.review-withdrawn"
)]
pub struct ReviewWithdrawnEmail {
    pub sender: String,
    pub title: String,
    pub version: String,
    pub note: Option<String>,
}
