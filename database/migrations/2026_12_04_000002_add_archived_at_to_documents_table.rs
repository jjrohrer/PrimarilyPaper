use laravel::db::AnyTransaction;

/// (ai) Archiving hides an agreement from the team's list (and from MCP) without deleting anything; its history
/// stays, and it can be restored.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("documents", |table| {
            table.timestamp("archived_at").nullable();
        })
        .await
}
