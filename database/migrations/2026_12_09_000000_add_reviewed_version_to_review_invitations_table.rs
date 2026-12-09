use laravel::db::AnyTransaction;

/// (ai) The version the other side last answered on, so a later review can open with what changed since.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_invitations", |table| {
            table.uuid("reviewed_version_id").nullable();
            table.string("reviewed_version").nullable();
        })
        .await
}
