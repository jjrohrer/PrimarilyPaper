use laravel::db::AnyTransaction;

/// (ai) An agreement on standard terms records which standard (its name) and a fingerprint of that text, so saves
/// that would change it are refused. Agreements written from scratch leave both empty and stay freely editable.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("documents", |table| {
            table.string("standard").nullable();
            table.string("standard_hash").nullable();
        })
        .await
}
