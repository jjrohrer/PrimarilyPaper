use laravel::db::AnyTransaction;

/// (ai) Archiving a note takes it out of the inbox (and its unread count) without deleting it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("inbox_items", |table| {
            table.timestamp("archived_at").nullable();
        })
        .await
}
