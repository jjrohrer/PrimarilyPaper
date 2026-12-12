use laravel::db::Json;
use laravel::mail;
use laravel::model::create;
use laravel::str::{self, Uuid};
use laravel::time::{Dates, Timestamp, ToSpan};

use super::Outcome;
use super::mail::{
    AdvisorInvitationEmail, ReviewInvitationEmail, ReviewReminderEmail, ReviewUpdateEmail, ReviewWithdrawnEmail,
};
use super::models::ReviewInvitation;
use super::{
    InviteRefusal, NewInvitationDto, ProposalDto, RemindRefusal, RespondRefusal, ReviewDraftDto, ReviewerKey,
    UpdateRefusal, WithdrawRefusal, status,
};
use crate::domains::documents::blocks::{BlockKind, Effect};
use crate::domains::documents::edits::{self, Edit};
use crate::domains::documents::{self, DocumentViewDto};
use crate::domains::hashing;
use crate::domains::inbox::{self, InboxTone, NewInboxItemDto};
use crate::domains::suggestions::{self, NewClusterDto, NewSuggestionDto, SuggestionRefusal};
use crate::models::User;

/// (ai) Invites someone to review the newest published version of one of the team's agreements: an emailed link to
/// that exact version, or, for `by_link`, the link itself for the sender to share (the only time it can be shown,
/// since only its hash is kept). None when the agreement is missing or another team's.
pub async fn invite(
    team_id: Uuid,
    document_id: Uuid,
    sender: &User,
    invitation: NewInvitationDto,
) -> laravel::Result<Option<Result<Option<String>, InviteRefusal>>> {
    let by_link = invitation.by_link;
    Ok(invite_with_token(team_id, document_id, sender, invitation)
        .await?
        .map(|outcome| outcome.map(|(_, token)| by_link.then(|| laravel::url::to(&format!("/review/{token}"))))))
}

/// (ai) A signer sent the agreement cold asks to review it first: the review page for them, as (invitation id,
/// link token). An earlier invitation of theirs that wasn't withdrawn continues, with a fresh link; otherwise they
/// are invited on the sender's behalf. The signing request stays open, so they can still sign later.
pub async fn review_for_signer(
    team_id: Uuid,
    document_id: Uuid,
    sender: &User,
    invitation: NewInvitationDto,
) -> laravel::Result<Option<Result<(Uuid, String), InviteRefusal>>> {
    let email = invitation.email.trim().to_lowercase();
    if let Some(existing) = ReviewInvitation::query()
        .filter(ReviewInvitation::document_id.eq(document_id))
        .filter(ReviewInvitation::email.eq(email.as_str()))
        .filter(ReviewInvitation::withdrawn_at.is_null())
        .order_by(ReviewInvitation::created_at.desc())
        .first()
        .await?
    {
        let token = str::random(48);
        ReviewInvitation::query()
            .filter(ReviewInvitation::id.eq(existing.id))
            .update()
            .token_hash(hashing::sha256(&token))
            .await?;
        return Ok(Some(Ok((existing.id, token))));
    }
    invite_with_token(team_id, document_id, sender, invitation).await
}

async fn invite_with_token(
    team_id: Uuid,
    document_id: Uuid,
    sender: &User,
    invitation: NewInvitationDto,
) -> laravel::Result<Option<Result<(Uuid, String), InviteRefusal>>> {
    let Some(current) = documents::status::current_in_team(team_id, document_id).await? else {
        return Ok(None);
    };
    if invitation.advisor && invitation.by_link {
        return Ok(Some(Err(InviteRefusal::AdvisorByLink)));
    }
    let Some(published) = documents::status::published_in_team(team_id, document_id).await? else {
        return Ok(Some(Err(InviteRefusal::NotPublished)));
    };
    // (ai) Reviewing a version everyone has already signed changes nothing: a new version is needed first.
    if let Some(signed) = crate::domains::signing::status::signed_version(document_id).await?
        && (signed == published.version || published.version.strip_suffix(".0") == Some(signed.as_str()))
    {
        return Ok(Some(Err(InviteRefusal::AlreadySigned(signed))));
    }

    let token = str::random(48);
    let version = published
        .version
        .strip_suffix(".0")
        .unwrap_or(&published.version)
        .to_string();
    let message = invitation
        .message
        .as_deref()
        .map(str::trim)
        .filter(|message| !message.is_empty())
        .map(str::to_string);
    let row = create!(ReviewInvitation {
        team_id,
        document_id,
        version_id: published.version_id,
        version: version.as_str(),
        content_hash: published.content_hash.as_str(),
        title: current.title.as_str(),
        invited_by: sender.id,
        name: invitation.name.trim(),
        email: if invitation.by_link {
            String::new()
        } else {
            invitation.email.trim().to_lowercase()
        },
        organization: invitation
            .organization
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty()),
        message: message.clone(),
        token_hash: hashing::sha256(&token),
        ready_to_sign: false,
        proposals: 0,
        reminders: 0,
        advisor: invitation.advisor,
        by_link: invitation.by_link,
    })
    .await?;

    if row.by_link {
        return Ok(Some(Ok((row.id, token))));
    }
    tell_invitee(&row, InboxTone::Info, asked_title(&row), asked_body(&row, &sender.name)).await?;
    if row.advisor {
        mail::to(row.email.as_str())
            .queue(AdvisorInvitationEmail {
                sender: sender.name.clone(),
                title: current.title.clone(),
                version,
                hash: published.content_hash.clone(),
                message,
                url: row.link(&token),
            })
            .await?;
    } else {
        mail::to(row.email.as_str())
            .queue(ReviewInvitationEmail {
                sender: sender.name.clone(),
                title: current.title.clone(),
                version,
                hash: published.content_hash.clone(),
                message,
                url: row.link(&token),
            })
            .await?;
    }

    Ok(Some(Ok((row.id, token))))
}

pub async fn mark_viewed(key: ReviewerKey<'_>) -> laravel::Result<()> {
    let Some(invitation) = status::find(key).await? else {
        return Ok(());
    };
    ReviewInvitation::query()
        .filter(ReviewInvitation::id.eq(invitation.id))
        .filter(ReviewInvitation::viewed_at.is_null())
        .update()
        .viewed_at(laravel::now())
        .await?;
    // (ai) Opening a different version than last time: remember the one they read before, as the baseline for
    // "what changed" when they never answered on it (lawyer round 4, item 7).
    if invitation.opened_version_id != Some(invitation.version_id) {
        let previous = invitation.opened_version_id;
        let previous_number = match previous {
            Some(id) => crate::domains::versioning::status::find(id)
                .await?
                .map(|version| status::short(&version.number)),
            None => None,
        };
        let query = ReviewInvitation::query().filter(ReviewInvitation::id.eq(invitation.id));
        if previous.is_some() {
            query
                .update()
                .opened_version_id(Some(invitation.version_id))
                .earlier_opened_version_id(previous)
                .earlier_opened_version(previous_number)
                .await?;
        } else {
            query.update().opened_version_id(Some(invitation.version_id)).await?;
        }
    }

    Ok(())
}

/// (ai) Saves the reviewer's work in progress (or clears it, when there's nothing left), returning when it was saved.
/// Not an answer: nothing reaches the sender, and no version changes. False when the link is unknown or withdrawn.
pub async fn save_draft(key: ReviewerKey<'_>, draft: ReviewDraftDto) -> laravel::Result<bool> {
    let Some(invitation) = status::find(key).await? else {
        return Ok(false);
    };
    if invitation.withdrawn_at.is_some() {
        return Ok(false);
    }
    let empty = draft.proposals.is_empty() && draft.note.trim().is_empty() && draft.open.is_none();
    ReviewInvitation::query()
        .filter(ReviewInvitation::id.eq(invitation.id))
        .update()
        .draft((!empty).then_some(Json(draft)))
        .draft_saved_at(laravel::now())
        .await?;

    Ok(true)
}

/// (ai) The reviewer moves their review to the newest published version, as the sender's "send update" would, but
/// keeping their link: what they answered last stays recorded as the version they reviewed, so the page shows what
/// changed since. Returns the version they're now on; None when the link is unknown, withdrawn, or already current.
pub async fn move_to_newest(key: ReviewerKey<'_>) -> laravel::Result<Option<String>> {
    let Some(invitation) = status::find(key).await? else {
        return Ok(None);
    };
    if invitation.withdrawn_at.is_some() {
        return Ok(None);
    }
    let Some(published) = status::newer_than(&invitation).await? else {
        return Ok(None);
    };
    let version = status::short(&published.version);
    ReviewInvitation::query()
        .filter(ReviewInvitation::id.eq(invitation.id))
        .update()
        .version_id(published.version_id)
        .version(version.clone())
        .content_hash(published.content_hash.clone())
        .responded_at(None::<Timestamp>)
        .ready_to_sign(false)
        .proposals(0)
        .response(None::<String>)
        .await?;

    Ok(Some(version))
}

/// (ai) The other side's answer: their proposals (as one suggestion cluster for the sender to decide on), a note,
/// and whether they're ready to sign. They may answer again; the invitation keeps the latest answer, and each set of
/// proposals is its own cluster. Returns how many changes were proposed. None when the link is unknown.
pub async fn respond(
    key: ReviewerKey<'_>,
    proposals: Vec<ProposalDto>,
    response: Option<&str>,
    ready_to_sign: bool,
    signatory: Option<super::SignatoryDto>,
) -> laravel::Result<Option<Result<usize, RespondRefusal>>> {
    let Some(invitation) = status::find(key).await? else {
        return Ok(None);
    };
    let Some(view) = documents::status::view_at(invitation.document_id, invitation.version_id).await? else {
        return Ok(None);
    };
    let inviter = User::find(invitation.invited_by)
        .await?
        .ok_or_else(|| laravel::Error::msg("(ai) an invitation's sender exists (cascade on delete)"))?;
    if invitation.withdrawn_at.is_some() {
        return Ok(Some(Err(RespondRefusal::Withdrawn(inviter.name))));
    }
    if invitation.declined_at.is_some() {
        return Ok(Some(Err(RespondRefusal::Declined(inviter.name))));
    }
    let response = response.map(str::trim).filter(|text| !text.is_empty());
    // (ai) An advisor answers with proposals or a note; whether it's ready to sign is the other side's call.
    let ready_to_sign = ready_to_sign && !invitation.advisor;
    if invitation.advisor && proposals.is_empty() && response.is_none() {
        return Ok(Some(Err(RespondRefusal::EmptyAdvice)));
    }
    if !invitation.advisor && proposals.is_empty() && !ready_to_sign {
        return Ok(Some(Err(RespondRefusal::Empty)));
    }

    let mut suggestions = Vec::with_capacity(proposals.len());
    for (index, proposal) in proposals.iter().enumerate() {
        match to_edit(&view, proposal) {
            Ok(edit) => suggestions.push(NewSuggestionDto {
                edit,
                rationale: proposal.reason.trim().to_string(),
            }),
            Err(problem) => {
                return Ok(Some(Err(RespondRefusal::Invalid {
                    position: index + 1,
                    problem,
                })));
            }
        }
    }

    let count = suggestions.len();
    // (ai) Only a "ready to sign" answer names who signs: a reviewer who proposed changes (often counsel) is not the
    // signer, and once was pre-filled as one on the send form.
    let signatory = signatory.filter(|_| ready_to_sign && count == 0);
    let mut cluster_id = None;
    if count > 0 {
        let cluster = NewClusterDto {
            reviewer: invitation.who(),
            client: if invitation.advisor {
                "advisor review"
            } else {
                "counterparty review"
            }
            .to_string(),
            reviewed_hash: view.content_hash.clone(),
            summary: response
                .map(str::to_string)
                .unwrap_or_else(|| format!("Proposed {count} change{}.", plural(count))),
            suggestions,
        };
        match suggestions::ops::propose(&inviter, &view, cluster).await? {
            Ok(id) => cluster_id = Some(id),
            Err(SuggestionRefusal::Invalid { position, problem }) => {
                return Ok(Some(Err(RespondRefusal::Invalid { position, problem })));
            }
            Err(refusal) => {
                return Ok(Some(Err(RespondRefusal::Invalid {
                    position: 1,
                    problem: refusal.to_string(),
                })));
            }
        }
    }

    ReviewInvitation::query()
        .filter(ReviewInvitation::id.eq(invitation.id))
        .update()
        .responded_at(laravel::now())
        .ready_to_sign(ready_to_sign && count == 0)
        .proposals(count as i32)
        .response(response.map(str::to_string))
        // (ai) A later "ready to sign" keeps the decisions on their earlier proposals in view.
        .cluster_id(cluster_id.or(invitation.cluster_id))
        .reviewed_version_id(Some(invitation.version_id))
        .reviewed_version(Some(invitation.version.clone()))
        // (ai) Sent, so the work in progress is done with.
        .draft(None::<Json<ReviewDraftDto>>)
        .draft_saved_at(None::<Timestamp>)
        // (ai) A later answer that names no signer keeps the one named before.
        .signatory_name(
            signatory
                .as_ref()
                .map(|each| each.name.clone())
                .or(invitation.signatory_name.clone()),
        )
        .signatory_email(
            signatory
                .as_ref()
                .map(|each| each.email.clone())
                .or(invitation.signatory_email.clone()),
        )
        .signatory_title(match &signatory {
            Some(each) => each.title.clone(),
            None => invitation.signatory_title.clone(),
        })
        .await?;
    if let Some(account) = User::first_where(User::email.eq(invitation.email.as_str())).await? {
        inbox::ops::settle_leading_to(account.id, &format!("/review-requests/{}", invitation.id)).await?;
    }

    let (title, link) = if count > 0 {
        (
            format!(
                "{} proposed {count} change{} to {}",
                invitation.who(),
                plural(count),
                invitation.title
            ),
            format!("/agreements/{}/suggestions", invitation.document_id),
        )
    } else if invitation.advisor {
        (
            format!(
                "{} reviewed {} and proposed no changes",
                invitation.who(),
                invitation.title
            ),
            format!("/agreements/{}/review-invitations", invitation.document_id),
        )
    } else {
        // (ai) A "ready" on a version that has since been superseded (an open tab, or a race with publishing) is
        // recorded as given, but never reads as approval of the current text.
        let title = match status::newer_than(&invitation).await? {
            Some(newest) => format!(
                "{} is ready to sign version {} of {} ({} is current)",
                invitation.who(),
                invitation.version,
                invitation.title,
                status::short(&newest.version)
            ),
            None => format!("{} is ready to sign {}", invitation.who(), invitation.title),
        };
        (title, format!("/agreements/{}/signatures", invitation.document_id))
    };
    inbox::ops::deliver(
        inviter.id,
        NewInboxItemDto {
            tone: if count > 0 || invitation.advisor {
                InboxTone::Warning
            } else {
                InboxTone::Success
            },
            title,
            body: response.map(|text| format!("\u{201c}{text}\u{201d}")),
            link: Some(link),
        },
    )
    .await?;

    Ok(Some(Ok(count)))
}

/// (ai) The other side won't proceed (lawyer round 4, item 2): the review closes, their reason is kept as their answer,
/// and the sender hears at once. Returns the sender's name. None when the link is unknown, or it's the sender's own
/// advisor, whose part is advice, not whether the deal goes ahead.
pub async fn decline(
    key: ReviewerKey<'_>,
    reason: Option<&str>,
) -> laravel::Result<Option<Result<String, RespondRefusal>>> {
    let Some(invitation) = status::find(key).await? else {
        return Ok(None);
    };
    if invitation.advisor {
        return Ok(None);
    }
    let inviter = User::find(invitation.invited_by)
        .await?
        .ok_or_else(|| laravel::Error::msg("(ai) an invitation's sender exists (cascade on delete)"))?;
    if invitation.withdrawn_at.is_some() {
        return Ok(Some(Err(RespondRefusal::Withdrawn(inviter.name))));
    }
    if invitation.declined_at.is_some() {
        return Ok(Some(Err(RespondRefusal::Declined(inviter.name))));
    }
    let reason = reason
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string);
    ReviewInvitation::query()
        .filter(ReviewInvitation::id.eq(invitation.id))
        .update()
        .declined_at(Some(laravel::now()))
        .responded_at(laravel::now())
        .ready_to_sign(false)
        .proposals(0)
        .response(reason.clone())
        .draft(None::<Json<ReviewDraftDto>>)
        .draft_saved_at(None::<Timestamp>)
        .await?;
    if let Some(account) = User::first_where(User::email.eq(invitation.email.as_str())).await? {
        inbox::ops::settle_leading_to(account.id, &format!("/review-requests/{}", invitation.id)).await?;
    }
    // (ai) Their proposals stay on Suggestions, now marked, so nobody accepts a change from a party that has left.
    if let Some(cluster) = invitation.cluster_id {
        let body = match &reason {
            Some(reason) => format!(
                "{} won't proceed with this agreement: \u{201c}{reason}\u{201d}",
                invitation.who()
            ),
            None => format!("{} won't proceed with this agreement.", invitation.who()),
        };
        let _ = suggestions::ops::comment(
            invitation.team_id,
            invitation.document_id,
            cluster,
            &invitation.who(),
            &body,
        )
        .await?;
    }
    inbox::ops::deliver(
        inviter.id,
        NewInboxItemDto {
            tone: InboxTone::Warning,
            title: format!("{} won't proceed with {}", invitation.who(), invitation.title),
            body: reason.map(|text| format!("\u{201c}{text}\u{201d}")),
            link: Some(format!("/agreements/{}/review-invitations", invitation.document_id)),
        },
    )
    .await?;

    Ok(Some(Ok(inviter.name)))
}

/// (ai) Tells the other side what was decided on their proposals, by email with a fresh link (the old one stops
/// working, since only link hashes are kept). If a newer version has been published, their link moves to it and
/// their earlier answer is cleared, so they review it afresh. None when the invitation isn't this agreement's.
pub async fn send_update(
    team_id: Uuid,
    document_id: Uuid,
    invitation_id: Uuid,
    sender: &User,
    note: Option<&str>,
) -> laravel::Result<Option<Result<(), UpdateRefusal>>> {
    let Some(invitation) = of_agreement(team_id, document_id, invitation_id).await? else {
        return Ok(None);
    };
    if invitation.withdrawn_at.is_some() {
        return Ok(Some(Err(UpdateRefusal::Withdrawn)));
    }
    let Some(published) = documents::status::published_in_team(team_id, document_id).await? else {
        return Ok(None);
    };
    let decisions = status::decisions(team_id, document_id, invitation.cluster_id).await?;
    let newer = published.version_id != invitation.version_id;
    if decisions.is_empty() && !newer {
        return Ok(Some(Err(UpdateRefusal::NothingToTell)));
    }

    let token = str::random(48);
    let version = status::short(&published.version);
    // (ai) The latest note replaces the invitation's, so the review page shows what the sender said last.
    let note_text = note.map(str::trim).filter(|note| !note.is_empty()).map(str::to_string);
    if let Some(text) = &note_text {
        ReviewInvitation::query()
            .filter(ReviewInvitation::id.eq(invitation.id))
            .update()
            .message(Some(text.clone()))
            .await?;
    }
    // (ai) A shared link must keep working, so only an emailed one is replaced.
    let token_hash = if invitation.by_link {
        invitation.token_hash.clone()
    } else {
        hashing::sha256(&token)
    };
    let query = ReviewInvitation::query().filter(ReviewInvitation::id.eq(invitation.id));
    if newer {
        query
            .update()
            .token_hash(token_hash)
            .update_sent_at(laravel::now())
            .version_id(published.version_id)
            .version(version.clone())
            .content_hash(published.content_hash.clone())
            .viewed_at(None::<Timestamp>)
            // (ai) A new version sent to someone who walked away asks them again.
            .declined_at(None::<Timestamp>)
            .responded_at(None::<Timestamp>)
            .ready_to_sign(false)
            .proposals(0)
            .response(None::<String>)
            .await?;
    } else {
        query
            .update()
            .token_hash(token_hash)
            .update_sent_at(laravel::now())
            .await?;
    }
    if invitation.by_link {
        return Ok(Some(Ok(())));
    }

    let clip = |text: &str| {
        let short: String = text.chars().take(160).collect();
        if text.chars().count() > 160 {
            format!("{short}…")
        } else {
            short
        }
    };
    let line = |decision: &super::DecisionDto| {
        let mut line = if decision.text.is_empty() {
            decision.section.clone()
        } else {
            format!("{}: {}", decision.section, clip(&decision.text))
        };
        match (decision.outcome, &decision.published_text) {
            (Outcome::AcceptedWithChanges, Some(now)) => {
                line.push_str(&format!(" (accepted with changes; now reads: {})", clip(now)))
            }
            (Outcome::Adopted, _) => line.push_str(" (adopted in the published text)"),
            (Outcome::AcceptedNotPublished, _) => line.push_str(" (not yet published)"),
            (Outcome::Overtaken, _) => line.push_str(" (another proposal for this section was accepted)"),
            _ => {}
        }
        if let Some(answer) = &decision.answer {
            line.push_str(&format!(" (reason: {})", clip(answer)));
        }
        line
    };
    let pick = |wanted: &[Outcome]| -> Vec<String> {
        decisions
            .iter()
            .filter(|each| wanted.contains(&each.outcome))
            .map(line)
            .collect()
    };
    tell_invitee(
        &invitation,
        if newer { InboxTone::Info } else { InboxTone::Success },
        format!("{} answered your review of {}", sender.name, invitation.title),
        if newer {
            format!("What they decided on your proposals, and version {version} to review.")
        } else {
            "What they decided on your proposals.".to_string()
        },
    )
    .await?;
    mail::to(invitation.email.as_str())
        .queue(ReviewUpdateEmail {
            sender: sender.name.clone(),
            title: invitation.title.clone(),
            version,
            newer,
            hash: if newer {
                published.content_hash.clone()
            } else {
                invitation.content_hash.clone()
            },
            accepted: pick(&[
                Outcome::Accepted,
                Outcome::AcceptedNotPublished,
                Outcome::AcceptedWithChanges,
                Outcome::Adopted,
            ]),
            declined: pick(&[Outcome::NotAccepted, Outcome::Overtaken]),
            open: pick(&[Outcome::Open]),
            note: note.map(str::trim).filter(|note| !note.is_empty()).map(str::to_string),
            advisor: invitation.advisor,
            url: invitation.link(&token),
        })
        .await?;

    Ok(Some(Ok(())))
}

/// (ai) Reminds the other side, by hand, that they haven't answered yet: their link again, at most once a day. Returns
/// their name. None when the invitation isn't this agreement's.
pub async fn remind(
    team_id: Uuid,
    document_id: Uuid,
    invitation_id: Uuid,
) -> laravel::Result<Option<Result<String, RemindRefusal>>> {
    let Some(invitation) = of_agreement(team_id, document_id, invitation_id).await? else {
        return Ok(None);
    };
    if invitation.withdrawn_at.is_some() {
        return Ok(Some(Err(RemindRefusal::Withdrawn)));
    }
    if invitation.responded_at.is_some() {
        return Ok(Some(Err(RemindRefusal::Answered(invitation.name))));
    }
    if invitation.by_link {
        return Ok(Some(Err(RemindRefusal::ByLink(invitation.name))));
    }
    if !invitation.remindable() {
        return Ok(Some(Err(RemindRefusal::TooSoon(invitation.name))));
    }
    send_reminder(&invitation).await?;

    Ok(Some(Ok(invitation.name)))
}

/// (ai) Run hourly by the scheduler: anyone who still hasn't answered three days after their last email gets a
/// reminder, two at most (counting any sent by hand). A review is a favour, so it nudges less than signing does.
pub async fn send_due_reminders() -> laravel::Result<()> {
    let due_before = laravel::now().minus(3.days()).timestamp();
    for invitation in ReviewInvitation::query()
        .filter(ReviewInvitation::responded_at.is_null())
        .filter(ReviewInvitation::withdrawn_at.is_null())
        .filter(ReviewInvitation::reminders.lt(2))
        .filter(ReviewInvitation::by_link.eq(false))
        .get()
        .await?
    {
        if invitation.last_emailed() <= due_before {
            send_reminder(&invitation).await?;
        }
    }

    Ok(())
}

/// (ai) Only a hash of each link is stored, so a reminder carries a new link and the earlier one stops working.
async fn send_reminder(invitation: &ReviewInvitation) -> laravel::Result<()> {
    let token = str::random(48);
    ReviewInvitation::query()
        .filter(ReviewInvitation::id.eq(invitation.id))
        .update()
        .token_hash(hashing::sha256(&token))
        .reminded_at(laravel::now())
        .reminders(invitation.reminders + 1)
        .await?;
    let sender = User::find(invitation.invited_by)
        .await?
        .map(|user| user.name)
        .unwrap_or_default();

    mail::to(invitation.email.as_str())
        .queue(ReviewReminderEmail {
            sender,
            title: invitation.title.clone(),
            version: invitation.version.clone(),
            hash: invitation.content_hash.clone(),
            advisor: invitation.advisor,
            url: invitation.link(&token),
            sent_on: invitation.created_at.format("%b %-d, %Y"),
        })
        .await
}

/// (ai) Withdraws an invitation: their link then only says it was withdrawn, and they're told by email. Proposals
/// they already sent stay on the Suggestions page to decide on. Returns their name, whether they were an advisor and
/// whether the request was shared by link (and so not emailed).
/// None when the invitation isn't this agreement's.
pub async fn withdraw(
    team_id: Uuid,
    document_id: Uuid,
    invitation_id: Uuid,
    sender: &User,
    note: Option<&str>,
) -> laravel::Result<Option<Result<(String, bool, bool), WithdrawRefusal>>> {
    let Some(invitation) = of_agreement(team_id, document_id, invitation_id).await? else {
        return Ok(None);
    };
    if invitation.withdrawn_at.is_some() {
        return Ok(Some(Err(WithdrawRefusal::Already)));
    }
    ReviewInvitation::query()
        .filter(ReviewInvitation::id.eq(invitation.id))
        .update()
        .withdrawn_at(laravel::now())
        .await?;

    tell_invitee(
        &invitation,
        InboxTone::Warning,
        format!("{} withdrew the request to review {}", sender.name, invitation.title),
        "There's nothing more you need to do.".to_string(),
    )
    .await?;
    if invitation.by_link {
        return Ok(Some(Ok((invitation.name, invitation.advisor, true))));
    }
    mail::to(invitation.email.as_str())
        .queue(ReviewWithdrawnEmail {
            sender: sender.name.clone(),
            title: invitation.title.clone(),
            version: invitation.version.clone(),
            note: note.map(str::trim).filter(|note| !note.is_empty()).map(str::to_string),
        })
        .await?;

    Ok(Some(Ok((invitation.name, invitation.advisor, false))))
}

/// (ai) A new account, at sign-up: any review request already waiting for its email (unanswered, not withdrawn)
/// lands in its inbox, as if the account had existed when it was sent.
pub async fn claim_waiting(account: &User) -> laravel::Result<usize> {
    let waiting = ReviewInvitation::query()
        .filter(ReviewInvitation::email.eq(account.email.to_lowercase()))
        .filter(ReviewInvitation::responded_at.is_null())
        .filter(ReviewInvitation::withdrawn_at.is_null())
        .get()
        .await?;
    for invitation in &waiting {
        let sender = User::find(invitation.invited_by)
            .await?
            .map(|user| user.name)
            .unwrap_or_default();
        tell_invitee(
            invitation,
            InboxTone::Info,
            asked_title(invitation),
            asked_body(invitation, &sender),
        )
        .await?;
    }
    Ok(waiting.len())
}

/// (ai) The inbox note asking them to review: advice for the sender's advisor, an answer for the other side.
fn asked_title(invitation: &ReviewInvitation) -> String {
    if invitation.advisor {
        format!("Your advice on {}", invitation.title)
    } else {
        format!("Please review {}", invitation.title)
    }
}

fn asked_body(invitation: &ReviewInvitation, sender: &str) -> String {
    if invitation.advisor {
        format!(
            "{sender} asks for your advice on version {}: propose changes, each with a reason.",
            invitation.version
        )
    } else {
        format!(
            "{sender} asks you to review version {}: propose changes, or confirm it is ready to sign.",
            invitation.version
        )
    }
}

/// (ai) A note in the invitee's inbox when they have an account with the invited email; it opens their review page.
async fn tell_invitee(
    invitation: &ReviewInvitation,
    tone: InboxTone,
    title: String,
    body: String,
) -> laravel::Result<()> {
    let Some(account) = User::first_where(User::email.eq(invitation.email.as_str())).await? else {
        return Ok(());
    };
    inbox::ops::deliver(
        account.id,
        NewInboxItemDto {
            tone,
            title,
            body: Some(body),
            link: Some(format!("/review-requests/{}", invitation.id)),
        },
    )
    .await
}

async fn of_agreement(
    team_id: Uuid,
    document_id: Uuid,
    invitation_id: Uuid,
) -> laravel::Result<Option<ReviewInvitation>> {
    ReviewInvitation::query()
        .filter(ReviewInvitation::id.eq(invitation_id))
        .filter(ReviewInvitation::team_id.eq(team_id))
        .filter(ReviewInvitation::document_id.eq(document_id))
        .first()
        .await
}

/// (ai) A proposal as an edit to the version they read. On standard terms, a section of the terms takes a Change;
/// Cover Page values, existing Changes and anything in an agreement written from scratch are reworded.
fn to_edit(view: &DocumentViewDto, proposal: &ProposalDto) -> Result<Edit, String> {
    let section = view
        .sections
        .iter()
        .find(|section| section.id == proposal.section_id)
        .ok_or("that section isn't in the version you read.")?;
    let content = edits::spans_from_text(proposal.text.trim(), |key| {
        view.find_section(key).map(|section| section.id.clone())
    })
    .map_err(|key| format!("{{{{{key}}}}} isn't a section of this agreement."))?;
    let standard_section = view.standard.is_some() && matches!(section.kind, BlockKind::Clause | BlockKind::Paragraph);

    if standard_section {
        let effect = proposal.effect.unwrap_or(Effect::Replaces);
        if effect != Effect::Removes && proposal.text.trim().is_empty() {
            return Err("say what it should say instead, or propose removing it.".to_string());
        }
        return Ok(Edit::AddChange {
            section_id: format!("change-{}", &str::uuid().simple().to_string()[..8]),
            target: section.id.clone(),
            effect,
            content,
        });
    }
    if section.kind == BlockKind::Title {
        return Err("the title can't be changed this way.".to_string());
    }
    if proposal.text.trim().is_empty() && section.kind != BlockKind::Field {
        return Err("say what it should say instead.".to_string());
    }

    Ok(Edit::Reword {
        section_id: section.id.clone(),
        content,
        heading: None,
    })
}

fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}
