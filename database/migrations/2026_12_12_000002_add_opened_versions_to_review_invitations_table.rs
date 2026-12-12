use laravel::db::AnyTransaction;

/// (ai) The version a reviewer last opened, and the one before it when that was different: someone who read 1.0
/// and was moved to 1.1 before answering still gets "what changed since 1.0" (lawyer round 4, item 7).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_invitations", |table| {
            table.uuid("opened_version_id").nullable();
            table.uuid("earlier_opened_version_id").nullable();
            table.string("earlier_opened_version").nullable();
        })
        .await
}
