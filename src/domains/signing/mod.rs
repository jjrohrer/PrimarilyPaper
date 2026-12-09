//! (ai) Signing: sending one published version of an agreement to the people who sign it, and recording each
//! signature. A request pins the version's id, number and SHA-256, so what people sign can't move under them;
//! drafts and later versions don't touch it. Each signer gets an emailed link and needs no account. Signing records
//! the typed name, the time, and the IP address and browser it came from; once everyone has signed, everyone gets
//! the signed text as a plain-text file whose `shasum -a 256` is the hash on the page.

pub mod account_pages;
pub mod decline_pages;
pub mod email_pages;
pub mod file_pages;
pub mod mail;
mod models;
pub mod ops;
pub mod pages;
mod record;
pub mod reminder_pages;
pub mod seals;
pub mod sign_pages;
pub mod status;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::domains::documents::blocks::SectionDto;
use crate::domains::hashing::FingerprintDto;

/// (ai) A finished signature request on one version, as a copy of that version is checked against it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompletedDto {
    pub completed_at: Timestamp,
    pub signers: usize,
    pub record_number: Option<i32>,
    pub record_hash: Option<String>,
    /// (ai) The last seal of its seal chain (`seals.rs`): this text, signed by these people, in this order.
    pub signed_fingerprint: Option<String>,
}

/// (ai) One signer's link in a signed copy's seal chain (see `seals.rs`), in the order people signed.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SealDto {
    pub signer_id: Uuid,
    pub name: String,
    /// (ai) `sha256` of their email address.
    pub key: String,
    /// (ai) When they signed, exactly as it goes into the seal: `2027-01-06T14:02:00Z`.
    pub signed_at: String,
    pub seal: String,
}

/// (ai) How a signer is reached: the token from their emailed link, or their signed-in account and signer id.
#[derive(Clone, Copy)]
pub enum SignerKey<'a> {
    Token(&'a str),
    Account(&'a crate::models::User, Uuid),
}

/// (ai) One person asked to sign, and the side they sign for ("Provider", for "Acme, Inc.").
#[derive(Clone, Debug, PartialEq)]
pub struct NewSignerDto {
    pub party: String,
    pub organization: Option<String>,
    pub name: String,
    pub email: String,
    /// (ai) Their title when signing for a company ("CEO"): evidence of their authority to sign.
    pub title: Option<String>,
    /// (ai) Where notices under the agreement go.
    pub notice_address: Option<String>,
}

/// (ai) Where an agreement's newest signature request stands, and for which version, for the agreement list.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SigningStateDto {
    pub state: RequestState,
    pub version: String,
    /// (ai) The title it was sent under, which a later rename doesn't change.
    pub title: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestState {
    Open,
    Completed,
    Declined,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SignerState {
    Waiting,
    Viewed,
    Signed,
    Declined,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignerDto {
    pub id: Uuid,
    pub party: String,
    pub organization: Option<String>,
    pub name: String,
    pub title: Option<String>,
    pub notice_address: Option<String>,
    /// (ai) Shown to the sender's team only; None on the signing page, where signers see each other's names.
    pub email: Option<String>,
    pub state: SignerState,
    pub signed_at: Option<Timestamp>,
    pub signed_name: Option<String>,
    pub decline_reason: Option<String>,
    pub reminded_at: Option<Timestamp>,
    /// (ai) Whether the sender's team can send a reminder now; always false on the signer's own page.
    pub can_remind: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignatureRequestDto {
    pub id: Uuid,
    pub version: String,
    pub content_hash: String,
    pub sent_by: String,
    /// (ai) The viewer sent it: only they may change where a signer's link goes.
    pub sent_by_me: bool,
    pub sent_at: Timestamp,
    pub state: RequestState,
    pub completed_at: Option<Timestamp>,
    /// (ai) The viewer's own unsigned row on this open request, so they can sign from the app.
    pub mine: Option<Uuid>,
    /// (ai) A newer version has been published since this went out; the request still stands for its own version.
    pub superseded_by: Option<String>,
    /// (ai) This request's place in the signing log, once everyone has signed.
    pub record_number: Option<i32>,
    pub record_hash: Option<String>,
    pub signers: Vec<SignerDto>,
}

/// (ai) A side of the agreement, suggested from the Cover Page ("Provider: Acme, Inc.").
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartyDto {
    pub party: String,
    pub organization: Option<String>,
    /// (ai) The Cover Page describes this side as a person ("Sam Ortiz (Employee)", "an individual"), so the name is
    /// theirs and there's no company to sign for.
    pub person: bool,
    /// (ai) The Cover Page's "<Party> Notice Address", where it has one: the signer form starts from it.
    pub notice_address: Option<String>,
    /// (ai) The Cover Page has a notice address field for this party: it is the one source, so the signer form shows
    /// it rather than taking a second address (which could contradict a blank field).
    pub notice_on_cover: bool,
}

/// (ai) What would be sent for signature right now: the newest published version.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SendableDto {
    pub version: String,
    pub content_hash: String,
    pub parties: Vec<PartyDto>,
    /// (ai) Cover Page fields left blank in that version, worth filling in (and publishing) before anyone signs.
    pub unfilled: Vec<String>,
    /// (ai) Who a reviewer said will sign for their side, and that side's organization: the form starts from it.
    pub named_signer: Option<NamedSignerDto>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NamedSignerDto {
    pub name: String,
    pub email: String,
    pub title: Option<String>,
    pub organization: Option<String>,
}

/// (ai) An agreement's signing page: what can be sent, and every request so far, newest first.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SigningPageDto {
    pub id: Uuid,
    pub title: String,
    pub sendable: Option<SendableDto>,
    /// (ai) Drafts saved since the newest published version, which signing won't include.
    pub unpublished_drafts: bool,
    pub requests: Vec<SignatureRequestDto>,
    pub log: SigningLogDto,
}

/// (ai) An agreement's signing log, checked: each completed request's record, in order, linked by hashes.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SigningLogDto {
    pub entries: Vec<LogEntryDto>,
    /// (ai) Every record still hashes to what was logged, and each names the one before it.
    pub intact: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LogEntryDto {
    pub request_id: Uuid,
    pub number: i32,
    pub version: String,
    pub completed_at: Option<Timestamp>,
    pub record_hash: String,
    pub previous_record_hash: Option<String>,
    /// (ai) What's wrong with this entry, when the check fails here.
    pub problem: Option<String>,
}

/// (ai) Download links for a completed request's two files, by file name.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignedFilesDto {
    pub text_name: String,
    pub text_url: String,
    pub record_name: String,
    pub record_url: String,
}

/// (ai) Which of a completed request's files to download.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignedFile {
    Text,
    Record,
}

/// (ai) One signature request as a signed copy: the exact text, then the signature block, and the files once
/// everyone has signed. For the sender's team.
#[derive(Clone, Debug, Serialize)]
pub struct SignedCopyDto {
    pub document_id: Uuid,
    #[serde(skip)]
    pub version_id: Uuid,
    pub title: String,
    pub version: String,
    pub sent_by: String,
    pub state: RequestState,
    pub completed_at: Option<Timestamp>,
    pub signers: Vec<SignerDto>,
    pub sections: Vec<SectionDto>,
    pub fingerprint: FingerprintDto,
    pub files: Option<SignedFilesDto>,
    pub record_number: Option<i32>,
    pub record_hash: Option<String>,
    pub seals: Vec<SealDto>,
}

/// (ai) What a signer sees behind their link: the exact version, its hash and fingerprint, and who else signs.
#[derive(Clone, Debug, Serialize)]
pub struct SignerViewDto {
    /// (ai) A newer published version than the one this request is for: the page says so, and signing asks first.
    pub superseded_by: Option<String>,
    /// (ai) Where the Sign and Decline forms post: `/sign/{token}` or `/signatures/{signer}`.
    pub action: String,
    pub title: String,
    pub version: String,
    pub sent_by: String,
    /// (ai) The signer is the one who sent it: the page says "your copy to sign", not "X asks you to sign".
    pub sent_by_me: bool,
    pub state: RequestState,
    pub me: SignerDto,
    pub signers: Vec<SignerDto>,
    pub sections: Vec<SectionDto>,
    pub fingerprint: FingerprintDto,
    /// (ai) The signed text and signature record, once everyone has signed.
    pub files: Option<SignedFilesDto>,
    pub completed_at: Option<Timestamp>,
    pub record_number: Option<i32>,
    pub record_hash: Option<String>,
    pub seals: Vec<SealDto>,
    /// (ai) Whether its Standard Terms are word for word the published standard it names.
    pub standard_check: Option<crate::domains::templates::StandardCheckDto>,
    /// (ai) They reviewed an earlier version: what changed since, and what became of their proposals.
    pub since_review: Option<crate::domains::counterparty::SinceReviewDto>,
    #[serde(skip)]
    pub document_id: Uuid,
    #[serde(skip)]
    pub version_id: Uuid,
}

/// (ai) An agreement waiting for the viewer's signature.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WaitingDto {
    pub signer_id: Uuid,
    pub document_id: Uuid,
    pub title: String,
    pub version: String,
    pub party: String,
    /// (ai) Who sent it, and the side they're on ("Maya Chen", "Lumen Labs"), so the card says who it's from.
    pub sent_by: String,
    pub sent_by_organization: Option<String>,
    /// (ai) The viewer sent it themselves: the card says "you sent this" rather than "from <you>".
    pub sent_by_me: bool,
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum SendRefusal {
    #[error("Publish a version first: only a published version can be sent for signature.")]
    NotPublished,
    #[error("This agreement is already out for signature. Cancel that request to send a new one.")]
    AlreadyOut,
    #[error("Each signer needs their own email address.")]
    SameEmailTwice,
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ChangeEmailRefusal {
    #[error("This request is closed, so there's no one to send it to.")]
    Closed,
    #[error("{0} has already signed or declined.")]
    Done(String),
    #[error("Another signer on this request already has that email address.")]
    Taken,
    #[error("Only {0}, who sent this request, can change where a signer's link goes.")]
    NotSender(String),
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum RemindRefusal {
    #[error("This request is closed, so there's no one to remind.")]
    Closed,
    #[error("{0} has already signed or declined.")]
    Done(String),
    #[error("{0} was emailed in the last day. You can remind them once a day.")]
    TooSoon(String),
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum SignRefusal {
    #[error("You have already signed this agreement.")]
    AlreadySigned,
    #[error("This request is closed: {0}.")]
    Closed(&'static str),
    #[error(
        "The agreement no longer matches the version that was sent, so it can't be signed. Ask the sender to send it again."
    )]
    Changed,
    #[error(
        "Version {0} has been published since this request for version {1} was sent. Confirm that you are signing version {1} to continue."
    )]
    Superseded(String, String),
}

/// (ai) Whether a Cover Page description says this side is a person rather than a company.
pub fn describes_a_person(description: &str) -> bool {
    let lower = description.to_lowercase();
    [
        "(employee)",
        "an individual",
        "(individual)",
        "(contractor)",
        "(consultant)",
        "(advisor)",
        "(intern)",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

/// (ai) A party's short name from its Cover Page description: "Lumen Labs, Inc., a Delaware corporation (the
/// Company)" reads as "Lumen Labs, Inc.", and "Sam Ortiz (Employee)" as "Sam Ortiz".
pub fn short_name(description: &str) -> String {
    let mut name = description.trim();
    for cut in [", a ", ", an ", " (", ", which ", ", whose "] {
        if let Some(at) = name.find(cut) {
            name = &name[..at];
        }
    }
    name.trim().trim_end_matches(',').trim().to_string()
}

/// (ai) An email masked for public pages: its first letter and its domain ("s•••@jutly.com"). The domain is what
/// tells a reader whether the signers are the organisations they expect.
pub fn masked(email: &str) -> String {
    match email.split_once('@') {
        Some((local, domain)) => format!(
            "{}\u{2022}\u{2022}\u{2022}@{domain}",
            local.chars().next().unwrap_or('?')
        ),
        None => "\u{2022}\u{2022}\u{2022}".to_string(),
    }
}

/// (ai) A signer as the public verify page shows them: masked email, their key (sha256 of the email, as printed in
/// signed PDFs, so a visitor can check an address they expect without us revealing it) and when they signed.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicSignerDto {
    pub shown: String,
    pub key: String,
    pub signed_at: Option<Timestamp>,
}
