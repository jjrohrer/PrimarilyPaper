use laravel::db::AnyTransaction;

/// (ai) Who made each version and a one-line summary of what they did, so every section's history can say
/// exactly which changes were made and by whom.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("versions", |table| {
            table.foreign_id("author_id").nullable().references("users").null_on_delete();
            table.string("summary").nullable();
        })
        .await
}
