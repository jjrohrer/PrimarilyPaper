//! (ai) Every email the app sends, rendered with sample data, so the emails can be checked (and screenshotted) like
//! any other screen. Admin-only; nothing is sent.

use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::inertia::{self, Page, props};
use laravel::mail::{self, Email};
use laravel::prelude::*;
use laravel::url;
use serde::Serialize;

use crate::domains::counterparty::mail::{
    AdvisorInvitationEmail, ReviewInvitationEmail, ReviewReminderEmail, ReviewUpdateEmail, ReviewWithdrawnEmail,
};
use crate::domains::signing::mail::{SignatureReminderEmail, SignatureRequestEmail, SignedCopyEmail};
use crate::domains::teams::mail::{AddedToTeamEmail, TeamInvitationEmail};
use crate::domains::users;
use crate::models::User;

#[derive(Serialize)]
struct PreviewDto {
    slug: &'static str,
    name: &'static str,
    subject: String,
}

const SLUGS: [(&str, &str); 12] = [
    (
        "verify-email",
        "Verify your email (sent at sign-up and after changing your email)",
    ),
    (
        "reset-password",
        "Reset your password (sent from “Forgot your password?”)",
    ),
    ("added-to-team", "Added to a team (someone who already has an account)"),
    ("team-invitation", "Invited to a team (an address with no account yet)"),
    (
        "review-invitation",
        "Please review (to the other side, before signing; with their own link)",
    ),
    (
        "advisor-invitation",
        "Your advice on (to the sender's own advisor; opens from their account)",
    ),
    (
        "review-update",
        "Answer to a review (what was accepted, with a fresh link; to a newer version if published)",
    ),
    (
        "review-reminder",
        "Reminder to review (on request, or after 3 quiet days, twice at most; with a new link)",
    ),
    (
        "review-withdrawn",
        "Review withdrawn (their link no longer opens the agreement)",
    ),
    ("signature-request", "Please sign (to each signer, with their own link)"),
    (
        "signature-reminder",
        "Reminder to sign (on request, or after 3 days; with a new link)",
    ),
    (
        "signed-copy",
        "Signed by everyone (to every signer and the sender, with the signed text attached)",
    ),
];

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    users::admin::require_admin(&user)?;
    let mut previews = Vec::new();
    for (slug, name) in SLUGS {
        previews.push(PreviewDto {
            slug,
            name,
            subject: sample(slug)?.subject().to_string(),
        });
    }

    Ok(inertia::render(
        "domains/design-language/MailPreviews",
        props! { previews },
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(slug): Params<String>) -> laravel::Result<Email> {
    users::admin::require_admin(&user)?;
    if !SLUGS.iter().any(|(known, _)| *known == slug) {
        return Err(laravel::abort(404));
    }

    sample(&slug)
}

const SAMPLE_HASH: &str = "9f2c4e1ab37d05c8e6f1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f7";

fn sample(slug: &str) -> laravel::Result<Email> {
    match slug {
        "added-to-team" => mail::render(AddedToTeamEmail {
            inviter: "Sam Rivera".to_string(),
            team: "Acme Legal".to_string(),
            url: url::to("/teams/sample"),
        }),
        "signature-request" => mail::render(SignatureRequestEmail {
            sender: "Sam Rivera".to_string(),
            title: "Acme – Cloud Service Agreement".to_string(),
            version: "1.0".to_string(),
            party: "Customer".to_string(),
            hash: SAMPLE_HASH.to_string(),
            url: url::to("/sign/sample"),
        }),
        "review-invitation" => mail::render(ReviewInvitationEmail {
            sender: "Sam Rivera".to_string(),
            title: "Acme – Cloud Service Agreement".to_string(),
            version: "1.0".to_string(),
            hash: SAMPLE_HASH.to_string(),
            message: Some("Here's our standard agreement. Flag anything your legal team needs changed.".to_string()),
            url: url::to("/review/sample"),
        }),
        "advisor-invitation" => mail::render(AdvisorInvitationEmail {
            sender: "Sam Rivera".to_string(),
            title: "Acme – Cloud Service Agreement".to_string(),
            version: "1.0".to_string(),
            hash: SAMPLE_HASH.to_string(),
            message: Some("Before this goes to the university, can you check the liability cap?".to_string()),
            url: url::to("/review-requests/sample"),
        }),
        "review-update" => mail::render(ReviewUpdateEmail {
            advisor: false,
            sender: "Sam Rivera".to_string(),
            title: "Acme – Cloud Service Agreement".to_string(),
            version: "1.1".to_string(),
            newer: true,
            hash: SAMPLE_HASH.to_string(),
            accepted: vec!["Cover Page: Customer: Globex Corporation".to_string()],
            declined: vec![
                "A new Change (replaces Section 8.2): Liability is capped at three times the fees.".to_string(),
            ],
            open: Vec::new(),
            note: Some("We can't move on the cap, but the rest is in 1.1.".to_string()),
            url: url::to("/review/sample"),
        }),
        "review-reminder" => mail::render(ReviewReminderEmail {
            advisor: false,
            sender: "Sam Rivera".to_string(),
            title: "Acme – Cloud Service Agreement".to_string(),
            version: "1.0".to_string(),
            hash: SAMPLE_HASH.to_string(),
            url: url::to("/review/sample"),
            sent_on: "Dec 1, 2026".to_string(),
        }),
        "review-withdrawn" => mail::render(ReviewWithdrawnEmail {
            sender: "Sam Rivera".to_string(),
            title: "Acme – Cloud Service Agreement".to_string(),
            version: "1.0".to_string(),
            note: Some("We've gone with another provider. Thanks for your time.".to_string()),
        }),
        "signature-reminder" => mail::render(SignatureReminderEmail {
            sender: "Sam Rivera".to_string(),
            title: "Acme – Cloud Service Agreement".to_string(),
            version: "1.0".to_string(),
            party: "Customer".to_string(),
            hash: SAMPLE_HASH.to_string(),
            url: url::to("/sign/sample"),
            sent_on: "Dec 1, 2026".to_string(),
        }),
        "signed-copy" => mail::render(SignedCopyEmail {
            title: "Acme – Cloud Service Agreement".to_string(),
            version: "1.0".to_string(),
            hash: SAMPLE_HASH.to_string(),
            file_name: "Acme – Cloud Service Agreement v1.0.txt".to_string(),
            record_name: "Acme – Cloud Service Agreement v1.0 signatures.txt".to_string(),
            record_hash: "5d41402abc4b2a76b9719d911017c592ae0f4a2c9e3b8f7e1d6c0b5a49382716".to_string(),
            signatures: vec![
                "Sam Rivera for Provider (Acme, Inc.), 2026-12-04 15:02:11 UTC".to_string(),
                "Alex Kim for Customer (Globex), 2026-12-04 16:40:03 UTC".to_string(),
            ],
            text: laravel::mail::Attachment::from_bytes(b"Sample signed text\n".to_vec(), "sample.txt"),
            record: laravel::mail::Attachment::from_bytes(b"Sample signature record\n".to_vec(), "record.txt"),
        }),
        "team-invitation" => mail::render(TeamInvitationEmail {
            inviter: "Sam Rivera".to_string(),
            team: "Acme Legal".to_string(),
            app: laravel::config().app.name.clone(),
            url: url::to("/register"),
        }),
        "reset-password" => mail::render(ResetPasswordEmail {
            url: url::to("/reset-password/sample-token?email=sam%40example.com"),
            token: "sample-token".to_string(),
        }),
        _ => mail::render(VerificationEmail {
            url: url::to("/verify-email/1/sample?expires=0&signature=sample"),
        }),
    }
}
