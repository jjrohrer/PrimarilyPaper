//! (ai) Inbox: each person's notes inside the app, behind the bell in the top bar, like Jutly's bell inbox. Other
//! domains post to it (an invitation, later a finished AI review); a note stays unread until it is opened, and
//! opening it goes to its link. A note can be marked unread again, or archived out of the way. Email is sent separately by whoever posts, so a note works with or without one.

pub mod archive_pages;
mod models;
pub mod ops;
pub mod pages;
pub mod read_pages;
pub mod status;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// (ai) How a note looks: plain information, good news, or something that needs attention.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::prelude::Enum)]
#[serde(rename_all = "snake_case")]
pub enum InboxTone {
    Info,
    Success,
    Warning,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewInboxItemDto {
    pub tone: InboxTone,
    pub title: String,
    pub body: Option<String>,
    /// (ai) A path in the app, such as `/teams/…`.
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InboxItemDto {
    pub id: Uuid,
    pub tone: InboxTone,
    pub title: String,
    pub body: Option<String>,
    pub link: Option<String>,
    pub read: bool,
    pub archived: bool,
    pub created_at: Timestamp,
}
