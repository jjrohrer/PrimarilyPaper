use laravel::db::AnyTransaction;

/// (ai) A review request the sender shares themselves, as a link, instead of one we email: no email address, no
/// reminders, and the link stays the same for its whole life (an update moves it to the newer version).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_invitations", |table| {
            table.boolean("by_link").default(false);
        })
        .await
}
