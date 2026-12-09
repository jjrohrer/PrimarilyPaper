use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::{Dates, Timestamp, ToSpan};

use super::{RequestState, SignerDto, SignerState};

#[model]
pub(super) struct SignatureRequest {
    pub id: Uuid,
    pub team_id: Uuid,
    pub document_id: Uuid,
    pub version_id: Uuid,
    pub version: String,
    pub content_hash: String,
    pub title: String,
    pub sent_by: i64,
    pub completed_at: Option<Timestamp>,
    pub declined_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub record: Option<String>,
    pub record_number: Option<i32>,
    pub previous_record_hash: Option<String>,
    pub record_hash: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SignatureRequest {
    pub(super) fn state(&self) -> RequestState {
        if self.completed_at.is_some() {
            RequestState::Completed
        } else if self.declined_at.is_some() {
            RequestState::Declined
        } else if self.cancelled_at.is_some() {
            RequestState::Cancelled
        } else {
            RequestState::Open
        }
    }
}

#[model]
pub(super) struct Signer {
    pub id: Uuid,
    pub signature_request_id: Uuid,
    pub position: i32,
    pub party: String,
    pub organization: Option<String>,
    pub name: String,
    pub email: String,
    pub title: Option<String>,
    pub notice_address: Option<String>,
    pub token_hash: String,
    pub viewed_at: Option<Timestamp>,
    pub signed_at: Option<Timestamp>,
    pub signed_name: Option<String>,
    pub signed_ip: Option<String>,
    pub signed_user_agent: Option<String>,
    pub declined_at: Option<Timestamp>,
    pub decline_reason: Option<String>,
    pub reminded_at: Option<Timestamp>,
    pub reminders: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Signer {
    pub(super) fn pending(&self) -> bool {
        self.signed_at.is_none() && self.declined_at.is_none()
    }

    /// (ai) When this signer last got an email with their link: the request itself, or the latest reminder.
    pub(super) fn last_emailed(&self) -> Timestamp {
        self.reminded_at.unwrap_or(self.created_at)
    }

    /// (ai) The sender may remind someone once a day at most, counting the original email.
    pub(super) fn remindable(&self) -> bool {
        self.pending() && self.last_emailed().plus(24.hours()).is_past()
    }

    pub(super) fn into_dto(self, with_email: bool) -> SignerDto {
        let state = if self.signed_at.is_some() {
            SignerState::Signed
        } else if self.declined_at.is_some() {
            SignerState::Declined
        } else if self.viewed_at.is_some() {
            SignerState::Viewed
        } else {
            SignerState::Waiting
        };

        SignerDto {
            id: self.id,
            party: self.party,
            organization: self.organization,
            name: self.name,
            title: self.title,
            notice_address: self.notice_address,
            email: with_email.then_some(self.email),
            state,
            signed_at: self.signed_at,
            signed_name: self.signed_name,
            decline_reason: self.decline_reason,
            reminded_at: self.reminded_at,
            can_remind: false,
        }
    }
}
