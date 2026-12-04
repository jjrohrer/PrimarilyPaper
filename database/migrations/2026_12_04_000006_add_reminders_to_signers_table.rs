use laravel::db::AnyTransaction;

/// (ai) When a signer was last reminded, and how many reminders they've had, so reminders stay rare.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("signers", |table| {
            table.timestamp("reminded_at").nullable();
            table.integer("reminders").default(0);
        })
        .await
}
