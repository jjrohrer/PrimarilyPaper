use laravel::db::AnyTransaction;

/// (ai) When the other side said they won't proceed: the review is then closed, with their reason in `response`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_invitations", |table| {
            table.timestamp("declined_at").nullable();
        })
        .await
}
