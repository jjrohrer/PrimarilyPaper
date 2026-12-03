use laravel::db::AnyTransaction;

/// (ai) Accounts made before email verification existed were never sent a link. Rather than lock them out, count
/// their address as confirmed from when they signed up; everyone signing up or changing their email from now on
/// confirms it by link.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("UPDATE users SET email_verified_at = created_at WHERE email_verified_at IS NULL")
        .statement()
        .await?;

    Ok(())
}
