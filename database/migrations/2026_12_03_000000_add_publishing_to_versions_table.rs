use laravel::db::AnyTransaction;

/// (ai) A published version records the range of drafts it collapses, so authors keep every working version while
/// readers see one version per publish.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("versions", |table| {
            table.uuid("collapses_from_id").nullable();
            table.uuid("collapses_to_id").nullable();
            table.integer("collapsed_count").default(0);
            table.foreign_id("published_by").nullable().references("users").null_on_delete();
        })
        .await
}
