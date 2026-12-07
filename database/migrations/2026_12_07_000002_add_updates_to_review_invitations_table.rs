use laravel::db::AnyTransaction;

/// (ai) Telling the other side what was decided: an invitation remembers the suggestion cluster its latest answer
/// became, and when the sender last emailed them an update (each with a fresh link, as only link hashes are kept).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_invitations", |table| {
            table.uuid("cluster_id").nullable();
            table.timestamp("update_sent_at").nullable();
        })
        .await
}
