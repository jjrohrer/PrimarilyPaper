use laravel::db::Json;
use laravel::model::model;

use laravel::str::Uuid;
use laravel::time::{Dates, Timestamp, ToSpan};

#[model]
pub(super) struct ReviewInvitation {
    pub id: Uuid,
    pub team_id: Uuid,
    pub document_id: Uuid,
    pub version_id: Uuid,
    pub version: String,
    pub content_hash: String,
    pub title: String,
    pub invited_by: i64,
    pub name: String,
    pub email: String,
    pub organization: Option<String>,
    pub message: Option<String>,
    pub token_hash: String,
    pub viewed_at: Option<Timestamp>,
    pub responded_at: Option<Timestamp>,
    pub ready_to_sign: bool,
    pub proposals: i32,
    pub response: Option<String>,
    pub cluster_id: Option<Uuid>,
    pub update_sent_at: Option<Timestamp>,
    pub reminded_at: Option<Timestamp>,
    pub reminders: i32,
    pub withdrawn_at: Option<Timestamp>,
    pub reviewed_version_id: Option<Uuid>,
    pub reviewed_version: Option<String>,
    pub signatory_name: Option<String>,
    pub signatory_email: Option<String>,
    pub signatory_title: Option<String>,
    pub draft: Option<Json<super::ReviewDraftDto>>,
    pub draft_saved_at: Option<Timestamp>,
    #[default]
    pub advisor: bool,
    pub declined_at: Option<Timestamp>,
    pub opened_version_id: Option<Uuid>,
    pub earlier_opened_version_id: Option<Uuid>,
    pub earlier_opened_version: Option<String>,
    #[default]
    pub by_link: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ReviewInvitation {
    /// (ai) "Jane Doe (Acme, Inc.)": how the other side is named on suggestions and notes. The sender's own advisor
    /// reads "Dana Lee (your advisor)", since only the sender's team sees those names.
    pub(super) fn who(&self) -> String {
        if self.advisor {
            return format!("{} (your advisor)", self.name);
        }
        match &self.organization {
            // (ai) "Alex Kim, Umbrella Corp. (outside counsel)" rather than brackets inside brackets.
            Some(organization) if organization.contains('(') => format!("{}, {organization}", self.name),
            Some(organization) => format!("{} ({organization})", self.name),
            None => self.name.clone(),
        }
    }

    /// (ai) Where their emails send them: the emailed link for the other side; the in-app page for an advisor, who
    /// works from a signed-in account.
    pub(super) fn link(&self, token: &str) -> String {
        if self.advisor {
            laravel::url::to(&format!("/review-requests/{}", self.id))
        } else {
            laravel::url::to(&format!("/review/{token}"))
        }
    }

    /// (ai) Still waiting on their answer: not answered yet and not withdrawn.
    pub(super) fn awaiting(&self) -> bool {
        self.responded_at.is_none() && self.withdrawn_at.is_none()
    }

    /// (ai) When they last got an email with their link: the invitation, an update or the latest reminder.
    pub(super) fn last_emailed(&self) -> Timestamp {
        [self.reminded_at, self.update_sent_at]
            .into_iter()
            .flatten()
            .fold(
                self.created_at,
                |latest, each| if each > latest { each } else { latest },
            )
    }

    /// (ai) The sender may remind them once a day at most, counting the original email.
    pub(super) fn remindable(&self) -> bool {
        !self.by_link && self.awaiting() && self.last_emailed().plus(24.hours()).is_past()
    }
}
