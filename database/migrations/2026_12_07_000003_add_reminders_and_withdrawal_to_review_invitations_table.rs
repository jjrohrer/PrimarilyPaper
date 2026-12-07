use laravel::db::AnyTransaction;

/// (ai) Reminding the other side (when, and how many times, so reminders stay rare) and withdrawing an invitation,
/// after which their link only says so.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_invitations", |table| {
            table.timestamp("reminded_at").nullable();
            table.integer("reminders").default(0);
            table.timestamp("withdrawn_at").nullable();
        })
        .await
}
