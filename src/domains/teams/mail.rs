//! (ai) Emails about team membership. Views are in `resources/views/mail/`; both share the app's mail frame.

use laravel::mail::Mailable;
use serde::Serialize;

/// (ai) To someone who already has an account: they're in the team now.
#[derive(Mailable, Serialize)]
#[mail(subject = "{inviter} added you to {team}", view = "mail.added-to-team")]
pub struct AddedToTeamEmail {
    pub inviter: String,
    pub team: String,
    pub url: String,
}

/// (ai) To an address with no account yet: signing up with it joins the team.
#[derive(Mailable, Serialize)]
#[mail(subject = "{inviter} invited you to {team} on {app}", view = "mail.team-invitation")]
pub struct TeamInvitationEmail {
    pub inviter: String,
    pub team: String,
    pub app: String,
    pub url: String,
}
