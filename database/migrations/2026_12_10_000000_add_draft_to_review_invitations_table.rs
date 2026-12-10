use laravel::db::AnyTransaction;

/// (ai) The reviewer's unsent proposals, saved as they work so they survive another device, a private window or a
/// colleague opening the same link. A draft is not an answer: the sender sees nothing until it is sent.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_invitations", |table| {
            table.jsonb("draft").nullable();
            table.timestamp("draft_saved_at").nullable();
        })
        .await
}
