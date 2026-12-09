use laravel::db;
use laravel::hash::Password;
use laravel::model::{create, update};

use crate::domains::{counterparty, signing, teams};
use crate::models::User;

/// (ai) Creates the account, its personal team, and any team memberships waiting for this email; signature and review
/// requests already sent to it land in its inbox.
pub async fn register(name: &str, email: &str, password: &Password) -> laravel::Result<User> {
    db::transaction(async |_| {
        let mut user = create!(User { name, email, password }).await?;
        teams::ops::create_team(&mut user, &format!("{name}'s team"), true).await?;
        // (ai) Someone who signed up because they were invited lands in that team, not their own empty one.
        if let Some(joined) = teams::ops::claim_invitations(&user).await?.first() {
            teams::ops::switch_to(&mut user, *joined).await?;
        }
        signing::ops::claim_waiting(&user).await?;
        counterparty::ops::claim_waiting(&user).await?;

        Ok(user)
    })
    .await
}

/// (ai) Returns whether the email changed. A new address must be confirmed again, so it starts unverified; links
/// sent to the old address stop working, because each link is tied to the address it was sent to.
pub async fn update_profile(user: &mut User, name: &str, email: &str) -> laravel::Result<bool> {
    if user.email == email {
        update!(user { name }).await?;
        return Ok(false);
    }
    update!(user {
        name,
        email,
        email_verified_at: None::<laravel::time::Timestamp>
    })
    .await?;

    Ok(true)
}

/// (ai) Admins cannot disable or demote themselves, so there is always someone who can undo a mistake.
pub async fn set_disabled(acting: &User, target: &mut User, disabled: bool) -> laravel::Result<bool> {
    if acting.id == target.id {
        return Ok(false);
    }
    let disabled_at = disabled.then(laravel::now);
    update!(target { disabled_at }).await?;

    Ok(true)
}

/// (ai) Marks the email as confirmed without the emailed link. Only the preview bypass calls this, and only outside
/// production, so test accounts can be made with addresses nobody reads.
pub async fn confirm_email_without_link(user: &mut User) -> laravel::Result<()> {
    let email_verified_at = Some(laravel::now());
    update!(user { email_verified_at }).await?;

    Ok(())
}

pub async fn set_admin(acting: &User, target: &mut User, is_admin: bool) -> laravel::Result<bool> {
    if acting.id == target.id {
        return Ok(false);
    }
    update!(target { is_admin }).await?;

    Ok(true)
}
