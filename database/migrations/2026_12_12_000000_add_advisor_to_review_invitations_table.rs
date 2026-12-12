use laravel::db::AnyTransaction;

/// (ai) A review request to the sender's own advisor (their lawyer, usually) rather than the other side: they reach it
/// only through a signed-in account, suggest changes, and are never asked who signs or whether it's ready to sign.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_invitations", |table| {
            table.boolean("advisor").default(false);
        })
        .await
}
