use super::{AccountRowDto, ViewerDto};
use crate::models::User;

pub async fn all_accounts() -> laravel::Result<Vec<AccountRowDto>> {
    let users = User::query().order_by(User::created_at.desc()).get().await?;

    Ok(users
        .into_iter()
        .map(|user| AccountRowDto {
            id: user.id,
            name: user.name,
            email: user.email,
            is_admin: user.is_admin,
            disabled: user.disabled_at.is_some(),
            created_at: user.created_at,
        })
        .collect())
}

pub fn viewer(user: &User) -> ViewerDto {
    ViewerDto {
        id: user.id,
        name: user.name.clone(),
        email: user.email.clone(),
        email_verified: user.email_verified_at.is_some(),
        is_admin: user.is_admin,
    }
}
