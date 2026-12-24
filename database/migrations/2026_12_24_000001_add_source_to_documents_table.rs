use laravel::db::AnyTransaction;

/// (ai) An agreement started as a copy of another (the previous agreement with the same client) remembers which one,
/// and which version it copied, so it can be compared with it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("documents", |table| {
            table.uuid("source_document_id").nullable();
            table.uuid("source_version_id").nullable();
        })
        .await
}
